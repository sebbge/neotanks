use crate::server::{BulletState, Protocol, ServerMessage, ShapeState, TankState};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{RwLock, mpsc::UnboundedSender};
use tokio::time;

mod models;
use models::{GameEvent, World};

mod types;
pub use types::*;

pub type Tx = UnboundedSender<Vec<u8>>;

pub struct Game {
  world: RwLock<World>,
  connections: RwLock<HashMap<u32, Tx>>,
}
impl Game {
  pub fn new() -> Arc<Self> {
    Arc::new(Self {
      world: RwLock::new(World::new()),
      connections: RwLock::new(HashMap::new()),
    })
  }

  pub fn start(self: Arc<Self>) {
    const TICK_RATE: u64 = 60;

    tokio::spawn(async move {
      let mut interval = time::interval(time::Duration::from_millis(1000 / TICK_RATE));
      let dt = 1.0 / TICK_RATE as f32;

      loop {
        interval.tick().await;
        self.tick(dt).await;
      }
    });
  }
  //

  pub async fn get_world_size(&self) -> f32 {
    self.world.read().await.size
  }

  pub async fn add_player(&self, name: String, tx: Tx) -> u32 {
    let id = crate::player_id();
    self.connections.write().await.insert(id, tx);
    self.world.write().await.add_tank(id, name.clone());

    if let Some(tank) = self.world.read().await.tanks.get(&id).cloned().map(|t| t.data) {
      let msg = ServerMessage::PlayerJoined {
        id: tank.id,
        name: tank.name,
        x: tank.pos.x,
        y: tank.pos.y,
      };
      self.broadcast_except(id, &msg).await;
    }

    id
  }

  pub async fn remove_player(&self, id: u32) {
    self.world.write().await.remove_tank(id);
    self.connections.write().await.remove(&id);

    self.broadcast(&ServerMessage::PlayerLeft { id }).await;
  }

  pub async fn update_player_input(&self, id: u32, new_pos: Vec2, new_angle: f32, shooting: bool) {
    if let Some(tank) = self.world.write().await.tanks.get_mut(&id) {
      tank.data.set_input(new_pos, new_angle, shooting);
    }
  }

  pub async fn upgrade_stat(&self, id: u32, stat_index: u8) {
    if let Some(tank) = self.world.write().await.tanks.get_mut(&id) {
      tank.upgrade_stat(stat_index);
    }
  }

  pub async fn tick(&self, dt: f32) {
    {
      let mut world = self.world.write().await;
      for id in world.tanks.keys().cloned().collect::<Vec<u32>>() {
        world.tank_shoot(id);
      }
    }

    for event in self.world.write().await.update(dt) {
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
              killer.data.kills += 1;
              killer.data.name.clone()
            } else {
              "Unknown".to_string()
            }
          } else {
            "Shape".to_string()
          };

          // death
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

    // todo: implement Into trait Tank -> TankState
    // todo: .serialize() to the binary protocol
    // todo: maybe world.get_state() or get_entities()
    let tanks: Vec<TankState> = world
      .tanks
      .values()
      .map(|t| TankState {
        id: t.data.id,
        x: t.data.pos.x,
        y: t.data.pos.y,
        angle: t.data.angle,
        radius: t.data.radius,
        health: t.data.health,
        max_health: t.data.max_health,
        level: t.data.level,
        xp: t.data.xp,
        stat_points: t.data.stat_points,
        color: t.data.color,
      })
      .collect();

    let bullets: Vec<BulletState> = world
      .bullets
      .values()
      .map(|b| BulletState {
        id: b.data.id,
        owner_id: b.data.owner_id,
        x: b.data.pos.x,
        y: b.data.pos.y,
        radius: b.data.radius,
        color: b.data.color,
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
    drop(world);

    self.broadcast(&msg).await;
  }

  async fn broadcast(&self, msg: &ServerMessage) {
    if let Ok(data) = Protocol::encode(msg) {
      for tx in self.connections.read().await.values() {
        let _ = tx.send(data.clone());
      }
    }
  }

  async fn broadcast_except(&self, except_id: u32, msg: &ServerMessage) {
    if let Ok(data) = Protocol::encode(msg) {
      for (id, tx) in self.connections.read().await.iter() {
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
