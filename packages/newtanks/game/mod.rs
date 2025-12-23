use engine::{
  types::{Id, Rect, Vec2},
  world::{Entity, World, WorldEvent},
};

mod bullet;
mod shape;
mod tank;

use crate::protocol::{ClientMessage, ServerMessage};
use rand::Rng;
use std::sync::Arc;
use tokio::{sync::RwLock, time};

mod clients;
use clients::{ClientRegistry, Tx};

pub struct GameState {
  clients: ClientRegistry,
  ops: RwLock<Vec<Op>>,
  world: RwLock<World>,
  tick_rate: RwLock<TickRate>,
}

#[derive(Clone)]
pub struct Game(Arc<GameState>);
impl Game {
  pub fn new(max_players: u32, tick_rate: TickRate) -> Self {
    let game = Arc::new(GameState {
      clients: ClientRegistry::new(max_players),
      world: RwLock::new(World::new(Rect::square(2000.0))),
      ops: RwLock::new(Vec::new()),
      tick_rate: RwLock::new(tick_rate),
    });

    tokio::spawn({
      let game = Arc::clone(&game);
      async move {
        let mut last = time::Instant::now();
        loop {
          let rate = *game.tick_rate.read().await as u32;
          let dt = 1.0 / rate as f32;
          let next_tick = last + time::Duration::from_secs_f32(dt);
          time::sleep_until(next_tick).await;
          last = time::Instant::now();

          let mut events = Vec::new();
          {
            let mut world = game.world.write().await;

            // spawn new shapes
            world.shape_spawn_timer += dt;
            let spawn_interval = world.shape_spawn_rate();
            while world.shape_spawn_timer >= spawn_interval {
              world.shape_spawn_timer -= spawn_interval;
              let rng: f32 = rand::rng().random();
              let shape = if rng < 0.6 {
                shape::new_square(Vec2::ZERO)
              } else if rng < 0.94 {
                shape::new_triangle(Vec2::ZERO)
              } else if rng < 0.99 {
                shape::new_pentagon(Vec2::ZERO)
              } else {
                shape::new_hexagon(Vec2::ZERO)
              };

              world.spawn_shape(shape);
            }

            //
            let ops: Vec<Op> = game.ops.write().await.drain(..).collect();
            for op in ops {
              match op {
                Op::AddPlayer { name, id } => {
                  let tank = tank::new_arenacloser(id, Vec2::ZERO, name);
                  let (name, pos) = world.add_tank(tank);
                  let (x, y) = pos.split();
                  events.push(WorldEvent::PlayerJoined { id, name, x, y });
                }
                Op::RemovePlayer { id } => {
                  if let Some(tank) = world.remove_tank(id) {
                    let name = tank.data.name;
                    events.push(WorldEvent::PlayerLeft { id, name });
                  }
                }
              }
            }

            events.extend(world.update(dt));
          }

          {
            let world = game.world.read().await;
            let state = world.get_world_state();

            for player_id in game.clients.get_player_ids().await {
              let view_center = if let Some(tank) = state.tanks.get(&player_id) {
                tank.data.pos
              } else if let Some(entity) = state.deaths.get(&player_id) {
                match entity {
                  Entity::Tank { id } => state.tanks.get(id).map(|t| t.data.pos).unwrap_or(Vec2::ZERO),
                  Entity::Shape { id } => state.shapes.get(id).map(|s| s.pos).unwrap_or(Vec2::ZERO),
                  _ => Vec2::ZERO,
                }
              } else {
                Vec2::ZERO
              };

              let base_width = 2500.0;
              let base_height = 1500.0;
              let scale = if let Some(tank) = state.tanks.get(&player_id) {
                tank.data.fov
              } else {
                1.0
              };

              let half_size = Vec2::new(base_width / scale * 0.5, base_height / scale * 0.5);
              let view_rect = Rect::new(view_center - half_size, view_center + half_size);

              let visible = state.grid.query(view_rect);

              // on_tick
              let tanks: Vec<_> = visible.tanks.iter().filter_map(|id| state.tanks.get(id)).collect();
              let bullets: Vec<_> = visible.bullets.iter().filter_map(|id| state.bullets.get(id)).collect();
              let shapes: Vec<_> = visible.shapes.iter().filter_map(|id| state.shapes.get(id)).collect();

              let msg = ServerMessage::World { tanks, bullets, shapes };
              if let Ok(data) = msg.encode() {
                game.clients.send_to(player_id, data).await;
              };
            }
          }

          for event in events {
            match event {
              WorldEvent::PlayerJoined { id, name, x, y } => {
                let msg = ServerMessage::PlayerJoined { id, name, x, y };
                if let Ok(data) = msg.encode() {
                  game.clients.broadcast_except(id, data).await;
                }
              }
              WorldEvent::PlayerLeft { id, .. } => {
                let msg = ServerMessage::PlayerLeft { id };
                if let Ok(data) = msg.encode() {
                  game.clients.broadcast(data).await;
                }
              }
              WorldEvent::TankKilled {
                killer_id,
                killer_name,
                victim_id,
                victim_name,
                victim_level,
                victim_xp,
                victim_kills,
              } => {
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
                  game.clients.broadcast(data).await;
                }
              }
            }
          }
        }
      }
    });

    Self(game)
  }

  #[allow(unused)]
  async fn spawn_initial_shapes(&self) {
    let mut world = self.0.world.write().await;
    let initial_shapes = world.max_shapes() / 2;
    for _ in 0..initial_shapes {
      let rng: f32 = rand::rng().random();
      let shape = if rng < 0.6 {
        shape::new_square(Vec2::ZERO)
      } else if rng < 0.94 {
        shape::new_triangle(Vec2::ZERO)
      } else if rng < 0.99 {
        shape::new_pentagon(Vec2::ZERO)
      } else {
        shape::new_hexagon(Vec2::ZERO)
      };

      world.spawn_shape(shape);
    }
  }

  pub async fn set_rate(&mut self, tick_rate: TickRate) {
    let mut r = self.0.tick_rate.write().await;
    *r = tick_rate
  }

  pub async fn connect(&self, tx: Tx) -> Option<Id> {
    self.0.clients.add(tx).await
  }

  pub async fn disconnect(&self, id: Id) {
    self.0.remove_player(id).await;
    self.0.clients.remove(id).await;
  }

  //

  pub async fn handle(&self, player_id: u32, data: &[u8]) {
    if let Ok(msg) = ClientMessage::decode(data) {
      match msg {
        ClientMessage::Join { name } => {
          self.0.add_player(player_id, name).await;

          let bounds = self.0.get_world_bounds().await;
          let msg = ServerMessage::Welcome { player_id, bounds };
          if let Ok(data) = msg.encode() {
            self.0.clients.send_to(player_id, data).await;
          }

          println!("Player {} joined", player_id);
        }
        ClientMessage::Leave => self.0.remove_player(player_id).await,

        ClientMessage::Input {
          move_x,
          move_y,
          target_angle,
          shooting,
        } => {
          let new_pos = Vec2::new(move_x, move_y);
          self.0.update_player_input(player_id, new_pos, target_angle, shooting).await;
        }

        ClientMessage::Upgrade { stat_index } => {
          self.0.upgrade_stat(player_id, stat_index).await;
        }

        ClientMessage::Ping { timestamp } => {
          let msg = ServerMessage::Pong { timestamp };
          if let Ok(data) = msg.encode() {
            self.0.clients.send_to(player_id, data).await;
          }
        }
      }
    }
  }

  pub async fn is_full(&self) -> bool {
    self.0.clients.is_full().await
  }

  pub async fn player_count(&self) -> u32 {
    self.0.clients.count().await
  }
}

impl GameState {
  async fn add_player(&self, id: Id, name: String) {
    if self.clients.has(id).await {
      self.ops.write().await.push(Op::AddPlayer { name, id });
    }
  }

  async fn remove_player(&self, id: Id) {
    self.ops.write().await.push(Op::RemovePlayer { id });
  }

  async fn upgrade_stat(&self, id: Id, stat_index: u8) {
    if let Some(tank) = self.world.write().await.tanks.get_mut(&id) {
      tank.upgrade_stat(stat_index);
    }
  }

  async fn update_player_input(&self, id: Id, new_pos: Vec2, new_angle: f32, shooting: bool) {
    if let Some(tank) = self.world.write().await.tanks.get_mut(&id) {
      tank.data.set_input(new_pos, new_angle, shooting);
    }
  }

  async fn get_world_bounds(&self) -> Rect {
    self.world.read().await.bounds
  }
}

#[repr(u32)]
#[derive(Clone, Copy)]
pub enum TickRate {
  Highest = 60,
  High = 48,
  Mid = 30,
  Low = 24,
  Lowest = 12,
}

enum Op {
  AddPlayer { name: String, id: u32 },
  RemovePlayer { id: u32 },
}
