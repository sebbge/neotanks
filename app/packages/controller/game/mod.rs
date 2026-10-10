use engine::types::{Angle, MouseInput, Vec2};
use engine::world::{World, WorldCommand, WorldEvent};

use crate::protocol::{ClientMessage, ServerMessage};
use std::sync::{
  Arc,
  atomic::{AtomicU16, Ordering},
};
use tokio::{sync::mpsc, time};

pub type GameTx = mpsc::Sender<GameCommand>;

pub enum GameCommand {
  Connect { player: Player },
  Disconnect { id: u32 },
  World(WorldCommand),
}

mod players;
pub use players::Player;
use players::PlayerRegistry;

#[derive(Clone)]
pub struct GameHandle {
  pub id: String,
  pub tx: GameTx,
  players: Arc<PlayerRegistry>,
  tps: Arc<AtomicU16>,
}
impl GameHandle {
  pub fn new<T: World>(game: &Game<T>, tx: GameTx) -> Self {
    Self { id: game.id.clone(), tx, players: game.players.clone(), tps: game.tps.clone() }
  }

  pub fn tps(&self) -> u16 {
    self.tps.load(Ordering::Relaxed)
  }

  pub fn player_count(&self) -> u32 {
    self.players.count()
  }

  pub fn player_ids(&self) -> Vec<u32> {
    self.players.ids()
  }
}

pub struct Game<T: World> {
  pub id: String,
  world: T,
  players: Arc<PlayerRegistry>,
  tps: Arc<AtomicU16>,
  tick_count: u32,
  last_tps_time: time::Instant,
}
impl<T: World> Game<T> {
  #[allow(clippy::new_ret_no_self)]
  pub fn new(gid: &str, world: T, rate: Rate) -> GameHandle {
    let (tx, rx) = mpsc::channel(32);

    let mut game = Self {
      id: gid.to_string(),
      world,
      players: PlayerRegistry::new(200),
      tps: Arc::new(AtomicU16::new(0)),
      tick_count: 0,
      last_tps_time: time::Instant::now(),
    };
    let handle = GameHandle::new(&game, tx);

    tokio::spawn(async move {
      game.run(rx, rate).await;
    });

    handle
  }

  async fn run(&mut self, mut rx: mpsc::Receiver<GameCommand>, _rate: Rate) {
    let simulation_rate = Rate(25);
    let dt = simulation_rate.dt();
    let mut simulation = simulation_rate.interval(dt);

    let network_rate = Rate(12);
    let mut network = network_rate.interval(network_rate.dt());

    loop {
      tokio::select! {
        biased;
        _ = simulation.tick() => self.simulation_tick(dt).await,
        _ = network.tick() => self.network_tick().await,
        Some(cmd) = rx.recv() => self.handle_cmd(cmd, dt).await,
      }
    }
  }

  async fn handle_cmd(&mut self, cmd: GameCommand, dt: f32) {
    match cmd {
      GameCommand::World(cmd) => {
        if let Some(event) = self.world.get_mut().handle(cmd).await {
          self.simulation_tick(dt).await; //TODO: not here
          match event {
            WorldEvent::Join { id, name, x, y } => self.handle_join(id, name, x, y).await,
            WorldEvent::Leave { id, name } => self.handle_leave(id, name).await,
          };
        }
      }
      GameCommand::Connect { player } => self.handle_connect(player),
      GameCommand::Disconnect { id } => self.handle_disconnect(id),
    }
  }

  fn handle_connect(&mut self, new_player: Player) {
    let id = new_player.id;
    if !self.players.add(new_player) {
      let msg = ServerMessage::Error { message: String::from("Lobby is full") };
      if let Ok(data) = msg.encode() {
        self.players.send_to(id, data);
      }
      return;
    };

    let bounds = *self.world.get().get_bounds();
    let defs = self.world.get().get_defs();

    let msg = ServerMessage::Welcome { id, bounds, defs };
    if let Ok(data) = msg.encode() {
      self.players.send_to(id, data);
    }
  }

  fn handle_disconnect(&mut self, id: u32) {
    self.world.get_mut().remove_cache(id);
    let _player = self.players.remove(id);
  }

  async fn handle_join(&self, id: u32, name: String, x: f32, y: f32) {
    let msg = ServerMessage::PlayerJoined { id, name, x, y };
    if let Ok(data) = msg.encode() {
      self.players.broadcast(data);
    }
  }

  async fn handle_leave(&mut self, id: u32, _name: String) {
    self.world.get_mut().remove_cache(id);

    let msg = ServerMessage::PlayerLeft { id };
    if let Ok(data) = msg.encode() {
      self.players.broadcast(data);
    }
  }

  async fn simulation_tick(&mut self, dt: f32) {
    let world = self.world.get_mut();
    world.fill_shapes().await;
    world.simulate(dt);

    self.tick_count += 1;
    let elapsed = self.last_tps_time.elapsed().as_secs_f32();
    if elapsed >= 1.0 {
      let tps = (self.tick_count as f32 / elapsed).round() as u16;
      self.tps.store(tps, Ordering::Relaxed);
      self.tick_count = 0;
      self.last_tps_time = time::Instant::now();
    }
  }

  async fn network_tick(&mut self) {
    let world = self.world.get_mut();

    //TODO: clean this (bot world cache)
    {
      use std::collections::HashSet;
      let player_set: HashSet<u32> = self.players.ids().into_iter().collect();
      let bot_ids: Vec<u32> = world.tank_ids().into_iter().filter(|id| !player_set.contains(id)).collect();
      for bot_id in bot_ids {
        world.build_delta(bot_id);
      }
    }

    for player_id in self.players.ids() {
      let (delta, death) = world.build_delta(player_id);

      let msg = ServerMessage::Delta {
        tanks_updated: delta.tanks,
        tanks_removed: delta.removed_tanks,
        bullets_updated: delta.bullets,
        bullets_removed: delta.removed_bullets,
        shapes_updated: delta.shapes,
        shapes_removed: delta.removed_shapes,
      };

      if let Ok(data) = msg.encode() {
        self.players.send_to(player_id, data);
      }

      // TODO: clean this
      if let Some(d) = death
        && let Some((killer_id, killer_name, victim_id, victim_name, victim_level, victim_xp, victim_kills)) =
          world.resolve_death(d)
      {
        let msg = ServerMessage::Death {
          killer_id,
          killer_name,
          victim_id,
          victim_name,
          level: victim_level,
          score: victim_xp,
          kills: victim_kills,
        };
        if let Ok(data) = msg.encode() {
          self.players.broadcast(data);
        }
      }
    }
  }
}

//

impl GameHandle {
  pub async fn handle(&self, id: u32, data: &[u8]) {
    if let Ok(msg) = ClientMessage::decode(data) {
      match msg {
        ClientMessage::Join { name } => {
          if let Some(tank) = domain::entity::evolve_tree::EVOLVE_TREE.spawn(id, 0, Vec2::ZERO, name) {
            //  tank.add_module(|| Box::new(domain::entity::tanks::mods::BotAI::default()));
            self.tx.send(GameCommand::World(WorldCommand::Add { tank })).await.unwrap();
          }
        }
        ClientMessage::Leave => {
          let _ = self.tx.send(GameCommand::World(WorldCommand::Del { id })).await;
        }
        ClientMessage::Input { x, y, ma, ml, mr, mx, my } => {
          let mov = Vec2::new(x, y);
          let angle = Angle::radians(ma);
          let mouse = MouseInput { left: ml, right: mr, pos: Vec2::new(mx, my) };
          let _ = self.tx.send(GameCommand::World(WorldCommand::Input { id, mov, angle, mouse })).await;
        }
        ClientMessage::Upgrade { stat } => {
          let _ = self.tx.send(GameCommand::World(WorldCommand::Stat { id, stat })).await;
        }
        ClientMessage::Evolve { mid } => {
          let _ = self.tx.send(GameCommand::World(WorldCommand::Evolve { id, mid })).await;
        }
        ClientMessage::Ping => {
          let tps = self.tps.load(Ordering::Relaxed);
          let msg = ServerMessage::Pong { id, tps };
          if let Ok(data) = msg.encode() {
            self.players.send_to(id, data);
          }
        }
      }
    }
  }

  pub async fn connect(&self, client: impl Into<Player>) {
    let player = client.into();
    println!("@{} -> {}", player.id, self.id);
    self.tx.send(GameCommand::Connect { player }).await.unwrap();
  }

  pub async fn disconnect(&self, id: u32) {
    self.tx.send(GameCommand::Disconnect { id }).await.unwrap();
  }
}

pub struct Rate(u32);
impl Rate {
  pub fn normal() -> Self {
    Self(24)
  }

  pub fn dt(&self) -> f32 {
    1.0 / self.0 as f32
  }

  pub fn interval(&self, dt: f32) -> time::Interval {
    time::interval(time::Duration::from_secs_f32(dt))
  }
}

pub enum Operation {
  //SummonTank { mid: u32, pos: Option<Vec2> },
  SummonBot { id: u32 },
  SetLevel { id: u32, level: u8 },
}
impl GameHandle {
  pub async fn op(&self, op: Operation) {
    match op {
      Operation::SummonBot { id } => {
        if let Some(mut bot) = domain::entity::evolve_tree::EVOLVE_TREE.spawn(id, 0, Vec2::ZERO, String::from("Bot")) {
          bot.prepend_module(|| Box::new(domain::entity::tanks::mods::BotAI::default()));
          self.tx.send(GameCommand::World(WorldCommand::Add { tank: bot })).await.unwrap();
        }
      }
      Operation::SetLevel { id, level } => {
        let _ = self.tx.send(GameCommand::World(WorldCommand::SetLevel { id, level })).await;
      }
    }
  }
}
