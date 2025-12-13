use crate::server::{BulletState, Protocol, ServerMessage, ShapeState, TankState};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{RwLock, mpsc};

mod models;
use models::{GameEvent, World};

pub type Tx = mpsc::UnboundedSender<Vec<u8>>;
pub type PlayerConnections = Arc<RwLock<HashMap<u32, Tx>>>;

#[derive(Debug, Clone, Copy, Default)]
pub struct Vec2 {
  pub x: f32,
  pub y: f32,
}

impl Vec2 {
  pub fn new(x: f32, y: f32) -> Self {
    Self { x, y }
  }

  pub fn normalized(&self) -> Self {
    let len = (self.x * self.x + self.y * self.y).sqrt();
    if len > 0.0 {
      Self {
        x: self.x / len,
        y: self.y / len,
      }
    } else {
      Self { x: 0.0, y: 0.0 }
    }
  }
}
pub struct GameState {
  pub world: Arc<RwLock<World>>,
  pub connections: PlayerConnections,
}

impl GameState {
  pub fn new() -> Self {
    Self {
      world: Arc::new(RwLock::new(World::new())),
      connections: Arc::new(RwLock::new(HashMap::new())),
    }
  }

  pub async fn add_player(&self, name: String, tx: Tx) -> u32 {
    let player_id = crate::tank_id();
    self.world.write().await.add_tank(player_id, name.clone());
    self.connections.write().await.insert(player_id, tx);

    let tank = self.world.read().await.tanks.get(&player_id).cloned();
    if let Some(t) = tank {
      let msg = ServerMessage::PlayerJoined {
        id: t.id,
        name: t.name,
        x: t.pos.x,
        y: t.pos.y,
      };
      self.broadcast_except(player_id, &msg).await;
    }

    player_id
  }

  pub async fn remove_player(&self, player_id: u32) {
    self.world.write().await.remove_tank(player_id);
    self.connections.write().await.remove(&player_id);

    let msg = ServerMessage::PlayerLeft { id: player_id };
    self.broadcast(&msg).await;
  }

  pub async fn update_input(&self, player_id: u32, move_x: f32, move_y: f32, target_angle: f32, shooting: bool) {
    let mut world = self.world.write().await;
    if let Some(tank) = world.tanks.get_mut(&player_id) {
      tank.set_input(move_x, move_y, target_angle, shooting);
    }
  }

  pub async fn upgrade_stat(&self, player_id: u32, stat_index: u8) {
    let mut world = self.world.write().await;
    if let Some(tank) = world.tanks.get_mut(&player_id) {
      tank.upgrade_stat(stat_index);
    }
  }

  pub async fn tick(&self, dt: f32) {
    // shoot tanks
    {
      let mut world = self.world.write().await;
      let tank_ids: Vec<u32> = world.tanks.keys().cloned().collect();
      for tank_id in tank_ids {
        world.tank_shoot(tank_id);
      }
    }

    // update world
    let events = self.world.write().await.update(dt);

    // handle events
    for event in events {
      #[allow(clippy::single_match)]
      #[allow(unreachable_patterns)]
      match event {
        GameEvent::TankKilled {
          killer_id,
          victim_id,
          victim_level,
          victim_xp,
          victim_kills,
        } => {
          let killer_name = if let Some(kid) = killer_id {
            let mut world = self.world.write().await;
            if let Some(killer) = world.tanks.get_mut(&kid) {
              killer.kills += 1;
              killer.name.clone()
            } else {
              "Unknown".to_string()
            }
          } else {
            "Shape".to_string()
          };

          if let Some(tx) = self.connections.read().await.get(&victim_id) {
            let msg = ServerMessage::Death {
              killer_id: killer_id.unwrap_or(0),
              killer_name,
              level: victim_level,
              score: victim_xp,
              kills: victim_kills,
            };
            if let Ok(data) = Protocol::encode(&msg) {
              let _ = tx.send(data);
            }
          }

          self.world.write().await.remove_tank(victim_id);

          let msg = ServerMessage::PlayerLeft { id: victim_id };
          self.broadcast(&msg).await;
        }
        _ => {}
      }
    }

    self.broadcast_world_state().await;
  }

  async fn broadcast_world_state(&self) {
    let world = self.world.read().await;

    let tanks: Vec<TankState> = world
      .tanks
      .values()
      .map(|t| TankState {
        id: t.id,
        x: t.pos.x,
        y: t.pos.y,
        angle: t.angle,
        radius: t.radius,
        health: t.health,
        max_health: t.max_health,
        level: t.level,
        xp: t.xp,
        stat_points: t.stat_points,
        color: t.color,
      })
      .collect();

    let bullets: Vec<BulletState> = world
      .bullets
      .values()
      .map(|b| BulletState {
        id: b.id,
        owner_id: b.owner_id,
        x: b.pos.x,
        y: b.pos.y,
        radius: b.radius,
        color: b.color,
      })
      .collect();

    let shapes: Vec<ShapeState> = world
      .shapes
      .values()
      .map(|s| ShapeState {
        id: s.id,
        shape_type: s.shape_type as u8,
        x: s.pos.x,
        y: s.pos.y,
        angle: s.angle,
        radius: s.radius,
        health: s.health,
        max_health: s.max_health,
        color: s.color,
      })
      .collect();

    let msg = ServerMessage::WorldState { tanks, bullets, shapes };
    drop(world); // !!

    self.broadcast(&msg).await;
  }

  async fn broadcast(&self, msg: &ServerMessage) {
    if let Ok(data) = Protocol::encode(msg) {
      let connections = self.connections.read().await;
      for tx in connections.values() {
        let _ = tx.send(data.clone());
      }
    }
  }

  async fn broadcast_except(&self, except_id: u32, msg: &ServerMessage) {
    if let Ok(data) = Protocol::encode(msg) {
      let connections = self.connections.read().await;
      for (id, tx) in connections.iter() {
        if *id != except_id {
          let _ = tx.send(data.clone());
        }
      }
    }
  }

  pub async fn send_to(&self, player_id: u32, msg: &ServerMessage) {
    if let Ok(data) = Protocol::encode(msg)
      && let Some(tx) = self.connections.read().await.get(&player_id)
    {
      let _ = tx.send(data);
    }
  }

  pub async fn player_count(&self) -> u64 {
    self.connections.read().await.len() as u64
  }
}

impl Default for GameState {
  fn default() -> Self {
    Self::new()
  }
}
