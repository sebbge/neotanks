use crate::protocol::output::{self, Encoder, Message, WorldInfo};
use engine::world::{Death, GridEntity, World, WorldCommand, WorldEvent};

use rustc_hash::FxHashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::sync::mpsc;

mod bots;
pub use bots::BotCommand;
use bots::BotRoster;
use domain::entity::tanks::mods::BotAI;

mod player;
pub use player::{IdSource, Player};
use player::{PlayerRegistry, Sent, Session};

mod command;
use command::ClientInputCommand;
pub use command::ServerInputCommand;

mod handle;
pub use handle::GameHandle;

mod clock;
pub use clock::Rate;
use clock::{Clock, ClockHandle};

mod arena;
use arena::Phase;

pub struct Game {
  pub id: String,
  world: World,
  clock: Clock,
  rate: Rate,
  world_info: WorldInfo,
  bases_version: u32,
  players: Arc<PlayerRegistry>,
  player_ids: Vec<u32>,
  sessions: FxHashMap<u32, Session>,
  deaths: Vec<(u32, Death)>,
  encoder: Encoder,
  bots: BotRoster,
  ids: IdSource,
  phase: Phase,
}

impl Game {
  const KILL_NOTICE: f32 = 3.0;

  pub fn spawn(gid: &str, mut world: World, rate: Rate, ids: IdSource) -> GameHandle {
    let (tx, rx) = mpsc::channel(256);

    world.seed(|| ids.fetch_add(1, Ordering::Relaxed));
    let mode = world.mode();
    let world_info = WorldInfo::new(rate.hz() as u8, &world);

    let mut game = Self {
      id: gid.to_string(),
      world,
      clock: Clock::new(),
      rate,
      world_info,
      bases_version: 0,
      players: PlayerRegistry::new(mode.rules.max_players),
      player_ids: Vec::new(),
      sessions: FxHashMap::default(),
      deaths: Vec::new(),
      encoder: Encoder::default(),
      bots: BotRoster::new(ids.clone(), mode.bots),
      ids,
      phase: Phase::Open,
    };
    let handle = GameHandle::new(&game, tx);

    tokio::spawn(async move { game.run(rx).await });

    handle
  }

  async fn run(&mut self, mut rx: mpsc::Receiver<ClientInputCommand>) {
    let dt = self.rate.dt();
    let mut ticker = self.rate.interval();

    loop {
      tokio::select! {
        biased;
        _ = ticker.tick() => self.tick(dt),
        Some(cmd) = rx.recv() => self.handle_cmd(cmd),
      }
    }
  }

  fn tick(&mut self, dt: f32) {
    self.simulation_tick(dt);
    self.death_tick();
    self.bases_tick();
    self.arena_tick(dt);
    self.bots_tick(dt);
    self.network_tick(dt);
    if self.clock.tick().is_multiple_of(self.rate.hz()) {
      self.players.broadcast(&self.world.leaderboard().encode());
    }
  }

  fn handle_cmd(&mut self, cmd: ClientInputCommand) {
    match cmd {
      ClientInputCommand::World(cmd) => {
        if let Some(event) = self.world.handle(cmd) {
          self.handle_event(event);
        }
      }
      ClientInputCommand::Connect { player } => self.handle_connect(player),
      ClientInputCommand::Disconnect { id, done } => {
        self.handle_disconnect(id);
        let _ = done.send(());
      }
      ClientInputCommand::Bots(cmd) => self.bots.command(cmd),
    }
  }

  fn handle_event(&mut self, event: WorldEvent) {
    let WorldEvent::Join { id } = event;
    if let Some(session) = self.sessions.get_mut(&id) {
      session.camera.stop();
    }
  }

  fn handle_connect(&mut self, new_player: Player) {
    let id = new_player.id;
    let out = new_player.out.clone();
    if !self.players.add(new_player) {
      let _ = out.try_send(output::Error { message: "Lobby is full" }.encode());
      return;
    };

    self.greet(id);
  }

  fn greet(&mut self, id: u32) {
    self.sessions.insert(id, Session::new(id));
    let _ = self.players.send_to(id, output::Welcome { player_id: id, world: &self.world_info }.encode());
    let _ = self.players.send_to(id, output::Bases(self.world.bases()).encode());
    let _ = self.players.send_to(id, self.world.leaderboard().encode());
  }

  fn handle_disconnect(&mut self, id: u32) {
    let _player = self.players.remove(id);
    self.sessions.remove(&id);
    if let Some(event) = self.world.handle(WorldCommand::Del { id }) {
      self.handle_event(event);
    }
  }

  fn simulation_tick(&mut self, dt: f32) {
    let world = &mut self.world;
    world.fill_shapes();
    world.simulate(dt);
    self.clock.advance();
  }

  fn death_tick(&mut self) {
    let world = &mut self.world;
    world.take_deaths(&mut self.deaths);

    for (victim_id, (victim, killer)) in &self.deaths {
      if let GridEntity::Tank(killer_id) = *killer
        && killer_id != *victim_id
        && self.sessions.contains_key(&killer_id)
      {
        let name = if victim.name.is_empty() { "an unnamed tank" } else { &victim.name };
        let _ = self.players.send_to(
          killer_id,
          output::Notify { text: &format!("You killed {name}"), paint: victim.paint, duration: Self::KILL_NOTICE }
            .encode(),
        );
      }
      if self.bots.on_death(*victim_id) {
        continue;
      }
      let Some(session) = self.sessions.get_mut(victim_id) else { continue };
      let killer_name = world
        .killer_name(*killer)
        .or_else(|| {
          self.deaths.iter().find(|(id, _)| GridEntity::Tank(*id) == *killer).map(|(_, (t, _))| t.name.clone())
        })
        .unwrap_or_default();
      let data = output::Death {
        level: victim.level,
        score: victim.xp,
        kills: victim.kills,
        victim_name: &victim.name,
        killer_name: &killer_name,
      }
      .encode();
      session.camera.follow(*killer);
      let _ = self.players.send_to(*victim_id, data);
    }
    self.deaths.clear();

    let events = world.events();
    for session in self.sessions.values_mut() {
      session.camera.follow_kills(events);
    }
  }

  fn bots_tick(&mut self, dt: f32) {
    self.bots.tick(dt, self.players.count());
    let world = &mut self.world;
    for (id, profile) in self.bots.spawns() {
      let Some(mut tank) = world.spawn(id, profile.name.clone()) else { continue };
      tank.prepend_module(Box::new(BotAI::new(profile)));
      world.handle(WorldCommand::Add { tank: Box::new(tank) });
    }
    for id in self.bots.leaves() {
      world.handle(WorldCommand::Del { id });
    }
  }

  fn network_tick(&mut self, dt: f32) {
    let world = &self.world;
    self.players.fill_ids(&mut self.player_ids);

    for &player_id in &self.player_ids {
      let Some(session) = self.sessions.get_mut(&player_id) else { continue };
      if session.view.needs_reset() && !self.players.can_send(player_id) {
        continue;
      }
      let viewpoint = session.camera.viewpoint(world, player_id);
      let data = self.encoder.snapshot(&mut session.view, world, viewpoint, self.clock.tick(), dt);
      if self.players.send_to(player_id, data) == Sent::Full {
        session.view.request_reset();
      }
    }
    self.world.clear_vanished();
  }
}
