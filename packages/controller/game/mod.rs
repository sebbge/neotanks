use engine::types::{
  MouseInput, {Angle, Radians, Vec2},
};
use engine::world::{Command, IdAllocator, World, WorldEvent, WorldSettings};

use crate::protocol::{ClientMessage, ServerMessage};
use std::sync::{
  Arc, Mutex,
  atomic::{AtomicU16, Ordering},
};
use tokio::{sync::mpsc, time};

mod clients;
use clients::{ClientRegistry, Tx};

#[derive(Clone)]
pub struct GameHandle {
  pub id: u32,
  pub tx: mpsc::Sender<Command>,
  clients: Arc<ClientRegistry>,
  tps: Arc<AtomicU16>,
}

pub struct Game {
  clients: Arc<ClientRegistry>,
  world: World,
  tps: Arc<AtomicU16>,
  tick_count: u32,
  last_tps_time: time::Instant,
}
impl Game {
  #[allow(clippy::new_ret_no_self)]
  pub fn new(settings: WorldSettings, rate: Rate) -> GameHandle {
    let (tx, rx) = mpsc::channel(32);

    let world_bounds = settings.bounds;
    let ids = Arc::new(Mutex::new(IdAllocator::new()));

    let clients = Arc::new(ClientRegistry::new(settings.max_players, Arc::clone(&ids)));
    let tps = Arc::new(AtomicU16::new(0));

    let client_reg = Arc::clone(&clients);
    let tps_game = Arc::clone(&tps);
    tokio::spawn(async move {
      let mut game = Self {
        clients: client_reg,
        world: World::new(settings, world_bounds, &domain::EVOLVE_TREE, ids),
        tps: tps_game,
        tick_count: 0,
        last_tps_time: time::Instant::now(),
      };
      game.run(rx, rate).await;
    });

    GameHandle {
      id: 0,
      tx,
      clients,
      tps,
    }
  }

  async fn run(&mut self, mut rx: mpsc::Receiver<Command>, _rate: Rate) {
    let simulation_rate = Rate(25);
    let dt = simulation_rate.dt();
    let mut simulation = simulation_rate.interval(dt);

    let network_rate = Rate(25);
    let mut network = network_rate.interval(network_rate.dt());

    loop {
      tokio::select! {
        _ = simulation.tick() => self.simulation_tick(dt).await,
        _ = network.tick() => self.network_tick().await,
        Some(cmd) = rx.recv() => {
          if let Some(event) = self.world.handle(cmd).await {
            self.simulation_tick(dt).await; //TODO: not here
            match event {
              WorldEvent::Connect { id } => self.handle_connect(id).await,
              WorldEvent::Join { id, name, x, y } => self.handle_join(id, name, x, y).await,
              WorldEvent::Leave { id, name } => self.handle_leave(id, name).await,
            }
          }
        }
      }
    }
  }

  async fn handle_connect(&mut self, id: u32) {
    let bounds = *self.world.get_bounds();
    let defs = self.world.get_defs();

    let msg = ServerMessage::Welcome { id, bounds, defs };
    if let Ok(data) = msg.encode() {
      self.clients.send_to(id, data).await;
    }
  }

  async fn handle_join(&mut self, id: u32, name: String, x: f32, y: f32) {
    let msg = ServerMessage::PlayerJoined { id, name, x, y };
    if let Ok(data) = msg.encode() {
      self.clients.broadcast(data).await;
    }
  }

  async fn handle_leave(&mut self, id: u32, _name: String) {
    let msg = ServerMessage::PlayerLeft { id };
    if let Ok(data) = msg.encode() {
      self.clients.broadcast(data).await;
    }

    self.world.remove_cache(id);
  }

  async fn fill_shapes(&mut self) {
    use domain::shapes;
    use engine::entity::shape::factory::ShapeFactory;
    use rand::Rng;

    let deficit = self.world.settings.max_shapes.saturating_sub(self.world.shape_count());
    for _ in 0..deficit {
      let rng: f32 = rand::rng().random();
      let shape = if rng < 0.6 {
        shapes::Square::spawn(Vec2::ZERO)
      } else if rng < 0.94 {
        shapes::Triangle::spawn(Vec2::ZERO)
      } else if rng < 0.99 {
        shapes::Pentagon::spawn(Vec2::ZERO)
      } else {
        shapes::Hexagon::spawn(Vec2::ZERO)
      };

      let _ = self.world.handle(Command::AddShape { shape }).await;
    }
  }

  async fn simulation_tick(&mut self, dt: f32) {
    self.fill_shapes().await;
    self.world.simulate(dt);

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
    let player_ids = self.clients.get_player_ids().await;
    for player_id in player_ids {
      let (delta, death) = self.world.build_delta(player_id);

      let msg = ServerMessage::Delta {
        tanks_updated: delta.tanks,
        tanks_removed: delta.removed_tanks,
        bullets_updated: delta.bullets,
        bullets_removed: delta.removed_bullets,
        shapes_updated: delta.shapes,
        shapes_removed: delta.removed_shapes,
      };

      if let Ok(data) = msg.encode() {
        self.clients.send_to(player_id, data).await;
      }

      // TODO: clean this
      if let Some(d) = death
        && let Some((killer_id, killer_name, victim_id, victim_name, victim_level, victim_xp, victim_kills)) =
          self.world.resolve_death(d)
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
          self.clients.broadcast(data).await;
        }
      }
    }
  }
}

//
impl GameHandle {
  pub async fn connect(&self, tx: Tx) -> Option<u32> {
    let id = self.clients.add(tx).await?;
    self.tx.send(Command::Connect { id }).await.ok()?;
    Some(id)
  }

  pub async fn disconnect(&self, id: u32) {
    let _ = self.tx.send(Command::Disconnect { id }).await;
    self.clients.remove(id).await;
  }

  pub async fn is_full(&self) -> bool {
    self.clients.is_full().await
  }

  pub async fn player_count(&self) -> u32 {
    self.clients.count().await
  }

  pub async fn handle(&self, player_id: u32, data: &[u8]) {
    if let Ok(msg) = ClientMessage::decode(data) {
      match msg {
        ClientMessage::Join { name } => self.add_player(player_id, name).await,
        ClientMessage::Leave => self.remove_player(player_id).await,
        ClientMessage::Input {
          x,
          y,
          ma,
          ml,
          mr,
          mx,
          my,
        } => {
          let mov = Vec2::new(x, y);
          let t_angle = Angle::radians(ma);
          let mouse = MouseInput {
            left: ml,
            right: mr,
            pos: Vec2::new(mx, my),
          };
          self.update_player_input(player_id, mov, t_angle, mouse).await;
        }
        ClientMessage::Upgrade { stat: stat_index } => {
          self.upgrade_stat(player_id, stat_index).await;
        }
        ClientMessage::Evolve { mid } => self.evolve(player_id, mid).await,
        ClientMessage::Ping => {
          let tps = self.tps.load(Ordering::Relaxed);
          let msg = ServerMessage::Pong { id: player_id, tps };
          if let Ok(data) = msg.encode() {
            self.clients.send_to(player_id, data).await;
          }
        }
      }
    }
  }

  async fn add_player(&self, id: u32, name: String) {
    if self.clients.has(id).await
      && let Some(tank) = domain::EVOLVE_TREE.spawn(id, 1, Vec2::ZERO, name)
    {
      self.tx.send(Command::Add { tank }).await.unwrap();
    }
  }

  async fn remove_player(&self, id: u32) {
    let _ = self.tx.send(Command::Del { id }).await;
  }

  async fn upgrade_stat(&self, id: u32, stat: u8) {
    let _ = self.tx.send(Command::Stat { id, stat }).await;
  }

  async fn evolve(&self, id: u32, mid: u16) {
    let _ = self.tx.send(Command::Evolve { id, mid }).await;
  }

  async fn update_player_input(&self, id: u32, mov: Vec2, angle: Angle<Radians>, mouse: MouseInput) {
    let _ = self.tx.send(Command::Input { id, mov, angle, mouse }).await;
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
