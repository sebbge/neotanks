use engine::{
  types::{Id, Rect, Vec2},
  world::{Command, World, WorldEvent, WorldSettings},
};

use crate::protocol::{ClientMessage, ServerMessage};
use rand::Rng;
use std::sync::Arc;
use tokio::{sync::mpsc, time};

mod clients;
use clients::{ClientRegistry, Tx};

#[derive(Clone)]
pub struct GameHandle {
  pub id: Id,
  pub tx: mpsc::Sender<Command>,
  clients: Arc<ClientRegistry>,
}

pub struct Game {
  clients: Arc<ClientRegistry>,
  world: World,
  shape_spawn_timer: f32,
}
impl Game {
  #[allow(clippy::new_ret_no_self)]
  pub fn new(max_players: u32, rate: Rate) -> GameHandle {
    let (tx, rx) = mpsc::channel(32);

    // todo: customization outside
    let world_settings = WorldSettings {
      shapes_per_area: 30.0,          // 20
      shape_spawn_rate_per_area: 0.5, // 0.5
    };
    let world_bounds = Rect::square(2000.0);

    let clients = Arc::new(ClientRegistry::new(max_players));

    let client_reg = Arc::clone(&clients);
    tokio::spawn(async move {
      let mut game = Self {
        clients: client_reg,
        world: World::new(world_settings, world_bounds),
        shape_spawn_timer: 0.0,
      };
      game.run(rx, rate).await;
    });

    GameHandle { id: 0, tx, clients }
  }

  async fn run(&mut self, mut rx: mpsc::Receiver<Command>, _rate: Rate) {
    let simulation_rate = Rate(60);
    let dt = simulation_rate.dt();
    let mut simulation = simulation_rate.interval(dt);

    let network_rate = Rate(16);
    let mut network = network_rate.interval(network_rate.dt());

    self.spawn_initial_shapes().await;
    loop {
      tokio::select! {
        _ = simulation.tick() => self.simulation_tick(dt).await,
        _ = network.tick() => self.network_tick().await,
        Some(cmd) = rx.recv() => {
          if let Some(event) = self.world.handle(cmd).await {
            self.simulation_tick(dt).await; //TODO: not here
            match event {
              WorldEvent::Join { id, name, x, y } => self.handle_join(id, name, x, y).await,
              WorldEvent::Leave { id, name } => self.handle_leave(id, name).await,
            }
          }
        }
      }
    }
  }

  async fn handle_join(&mut self, id: Id, name: String, x: f32, y: f32) {
    let bounds = *self.world.get_bounds();
    let defs = crate::entity::tanks::render_defs();
    let snap = self.world.build_full(id).await;

    let msg = ServerMessage::Init {
      id,
      bounds,
      defs,
      tanks: snap.tanks,
      bullets: snap.bullets,
      shapes: snap.shapes,
    };
    if let Ok(data) = msg.encode() {
      self.clients.send_to(id, data).await;
    }

    let msg = ServerMessage::PlayerJoined { id, name, x, y };
    if let Ok(data) = msg.encode() {
      self.clients.broadcast_except(id, data).await;
    }
  }

  async fn handle_leave(&mut self, id: Id, _name: String) {
    let msg = ServerMessage::PlayerLeft { id };
    if let Ok(data) = msg.encode() {
      self.clients.broadcast(data).await;
    }

    self.world.remove_cache(id);
  }

  async fn simulation_tick(&mut self, dt: f32) {
    use engine::entity::shape::ShapeFactory;
    self.shape_spawn_timer += dt;
    let spawn_interval = self.world.settings.shape_spawn_rate(self.world.get_bounds().area());
    while self.shape_spawn_timer >= spawn_interval {
      self.shape_spawn_timer -= spawn_interval;
      let rng: f32 = rand::rng().random();
      let shape = if rng < 0.6 {
        crate::entity::shapes::Square::new(Vec2::ZERO).0
      } else if rng < 0.94 {
        crate::entity::shapes::Triangle::new(Vec2::ZERO).0
      } else if rng < 0.99 {
        crate::entity::shapes::Pentagon::new(Vec2::ZERO).0
      } else {
        crate::entity::shapes::Hexagon::new(Vec2::ZERO).0
      };

      let _ = self.world.handle(Command::AddShape { shape }).await;
    }

    self.world.simulate(dt)
  }

  async fn network_tick(&mut self) {
    let player_ids = self.clients.get_player_ids().await;
    for player_id in player_ids {
      let (delta, death) = self.world.build_delta(player_id).await;

      let msg = ServerMessage::Delta {
        tanks_updated: delta.updated_tanks,
        tanks_removed: delta.removed_tanks,
        bullets_updated: delta.updated_bullets,
        bullets_removed: delta.removed_bullets,
        shapes_updated: delta.updated_shapes,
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

  async fn spawn_initial_shapes(&mut self) {
    use engine::entity::shape::ShapeFactory;
    let initial_shapes = self.world.settings.max_shapes(self.world.get_bounds().area()) / 2;
    for _ in 0..initial_shapes {
      let rng: f32 = rand::rng().random();
      let shape = if rng < 0.6 {
        crate::entity::shapes::Square::new(Vec2::ZERO).0
      } else if rng < 0.94 {
        crate::entity::shapes::Triangle::new(Vec2::ZERO).0
      } else if rng < 0.99 {
        crate::entity::shapes::Pentagon::new(Vec2::ZERO).0
      } else {
        crate::entity::shapes::Hexagon::new(Vec2::ZERO).0
      };

      let _ = self.world.handle(Command::AddShape { shape }).await;
    }
  }
}

//
impl GameHandle {
  pub async fn connect(&self, tx: Tx) -> Option<Id> {
    self.clients.add(tx).await
  }

  pub async fn disconnect(&self, id: Id) {
    self.remove_player(id).await;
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
          x: move_x,
          y: move_y,
          angle: target_angle,
          shooting,
        } => {
          let new_pos = Vec2::new(move_x, move_y);
          self.update_player_input(player_id, new_pos, target_angle, shooting).await;
        }
        ClientMessage::Upgrade { stat: stat_index } => {
          self.upgrade_stat(player_id, stat_index).await;
        }
        ClientMessage::Ping => {
          let msg = ServerMessage::Pong;
          if let Ok(data) = msg.encode() {
            self.clients.send_to(player_id, data).await;
          }
        }
      }
    }
  }

  async fn add_player(&self, id: Id, name: String) {
    use engine::entity::tank::TankFactory;
    if self.clients.has(id).await {
      let tank = crate::entity::tanks::ArenaCloser::new((id, Vec2::ZERO, name)).0;
      self.tx.send(Command::Add { tank }).await.unwrap();
    }
  }

  async fn remove_player(&self, id: Id) {
    let _ = self.tx.send(Command::Del { id }).await;
  }

  async fn upgrade_stat(&self, id: Id, stat: u8) {
    let _ = self.tx.send(Command::Stat { id, stat }).await;
  }

  async fn update_player_input(&self, id: Id, pos: Vec2, angle: f32, shoot: bool) {
    let _ = self.tx.send(Command::Input { id, pos, angle, shoot }).await;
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
