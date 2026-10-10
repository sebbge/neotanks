use crate::protocol::output::{self, Encoder, Message, WorldInfo};
use engine::world::{Death, World, WorldCommand, WorldEvent};

use rustc_hash::FxHashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

mod player;
pub use player::Player;
use player::{PlayerRegistry, Sent, Session};

mod command;
use command::ClientInputCommand;
pub use command::ServerInputCommand;

mod handle;
pub use handle::GameHandle;

mod clock;
pub use clock::Rate;
use clock::{Clock, ClockHandle};

pub struct Game<T: World> {
  pub id: String,
  world: T,
  clock: Clock,
  rate: Rate,
  world_info: WorldInfo,
  players: Arc<PlayerRegistry>,
  player_ids: Vec<u32>,
  sessions: FxHashMap<u32, Session>,
  deaths: Vec<(u32, Death)>,
  encoder: Encoder,
}

impl<T: World> Game<T> {
  pub fn spawn(gid: &str, world: T, rate: Rate) -> GameHandle {
    let (tx, rx) = mpsc::channel(256);

    let world_info = WorldInfo::new(rate.hz() as u8, world.get());
    let max_players = world.get().rules.max_players;

    let mut game = Self {
      id: gid.to_string(),
      world,
      clock: Clock::new(),
      rate,
      world_info,
      players: PlayerRegistry::new(max_players),
      player_ids: Vec::new(),
      deaths: Vec::new(),
      sessions: FxHashMap::default(),
      encoder: Encoder::default(),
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
        _ = ticker.tick() => self.tick(dt).await,
        Some(cmd) = rx.recv() => self.handle_cmd(cmd).await,
      }
    }
  }

  async fn tick(&mut self, dt: f32) {
    self.simulation_tick(dt).await;
    self.death_tick();
    self.network_tick(dt);
    if self.clock.tick().is_multiple_of(self.rate.hz()) {
      self.players.broadcast(&self.world.get().leaderboard().encode());
    }
  }

  async fn handle_cmd(&mut self, cmd: ClientInputCommand) {
    match cmd {
      ClientInputCommand::World(cmd) => {
        if let Some(event) = self.world.get_mut().handle(cmd).await {
          self.handle_event(event);
        }
      }
      ClientInputCommand::Connect { player } => self.handle_connect(player),
      ClientInputCommand::Disconnect { id } => self.handle_disconnect(id).await,
    }
  }

  fn handle_event(&mut self, event: WorldEvent) {
    match event {
      WorldEvent::Join { id, .. } => {
        if let Some(session) = self.sessions.get_mut(&id) {
          session.camera.stop();
        }
      }
      WorldEvent::Leave { .. } => {}
    }
  }

  fn handle_connect(&mut self, new_player: Player) {
    let id = new_player.id;
    let out = new_player.out.clone();
    if !self.players.add(new_player) {
      let _ = out.try_send(output::Error { message: "Lobby is full" }.encode());
      return;
    };

    self.sessions.insert(id, Session::new(id));
    let _ = self.players.send_to(id, output::Welcome { player_id: id, world: &self.world_info }.encode());
    let _ = self.players.send_to(id, self.world.get().leaderboard().encode());
  }

  async fn handle_disconnect(&mut self, id: u32) {
    let _player = self.players.remove(id);
    self.sessions.remove(&id);
    if let Some(event) = self.world.get_mut().handle(WorldCommand::Del { id }).await {
      self.handle_event(event);
    }
  }

  async fn simulation_tick(&mut self, dt: f32) {
    let world = self.world.get_mut();
    world.fill_shapes().await;
    world.simulate(dt);
    self.clock.advance();
  }

  fn death_tick(&mut self) {
    let world = self.world.get_mut();
    world.take_deaths(&mut self.deaths);

    for (victim_id, (victim, killer)) in self.deaths.drain(..) {
      let Some(session) = self.sessions.get_mut(&victim_id) else { continue };
      let killer_name = world.killer_name(killer).unwrap_or_default();
      let data = output::Death {
        killer_slot: session.view.slot_of(killer),
        level: victim.level,
        score: victim.xp,
        kills: victim.kills,
        victim_name: &victim.name,
        killer_name: &killer_name,
      }
      .encode();
      session.camera.follow(killer, victim.pos);
      let _ = self.players.send_to(victim_id, data);
    }
  }

  fn network_tick(&mut self, dt: f32) {
    let world = self.world.get();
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
  }
}
