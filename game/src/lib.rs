use std::{future::Future, sync::Arc};
use tokio::{sync::RwLock, time};

mod counters;
use counters::*;

mod world;
pub use world::*;

mod types;
pub use types::*;

mod conn;
pub use conn::Conn;

pub type Tick = (WorldState, Vec<GameEvent>, Conn);
#[repr(u32)]
pub enum TickRate {
  UltraHigh = 60,
  High = 48,
  Mid = 30,
  Low = 24,
  UltraLow = 12,
}

enum Op {
  AddPlayer { name: String, id: u32 },
  RemovePlayer { id: u32 },
}

pub struct Game {
  conns: Conn,
  max_conns: u32,
  ops: RwLock<Vec<Op>>,
  world: RwLock<World>,
}
impl Game {
  pub fn new() -> Arc<Self> {
    Arc::new(Self {
      conns: Conn::default(),
      max_conns: 50,
      world: RwLock::new(World::new(Rect::square(2000.0))),
      ops: RwLock::new(Vec::new()),
    })
  }

  pub fn start<F: Fn(Tick) -> Fut + Send + Sync + 'static, Fut: Future<Output = ()> + Send + 'static>(
    self: &Arc<Self>,
    tick_rate: TickRate,
    on_tick: F,
  ) {
    let game = self.clone();
    tokio::spawn(async move {
      let dt = 1.0 / tick_rate as u32 as f32;
      let period = time::Duration::from_secs_f64(dt as f64);
      let mut interval = time::interval_at(time::Instant::now() + period, period);

      loop {
        interval.tick().await;
        let tick = game.tick(dt).await;
        on_tick(tick).await
      }
    });
  }

  pub async fn tick(&self, dt: f32) -> Tick {
    let mut events = Vec::new();

    let mut ops = self.ops.write().await;
    for op in ops.drain(..) {
      match op {
        Op::AddPlayer { name, id } => {
          let tank = self.world.write().await.add_tank(id, name);
          let name = tank.data.name;
          let (x, y) = tank.data.pos.split();
          events.push(GameEvent::PlayerJoined { id, name, x, y });
        }
        Op::RemovePlayer { id } => {
          if let Some(tank) = self.world.write().await.remove_tank(id) {
            let name = tank.data.name;
            events.push(GameEvent::PlayerLeft { id, name });
          }
        }
      }
    }
    drop(ops);

    {
      let mut world = self.world.write().await;
      for id in world.tanks.keys().cloned().collect::<Vec<u32>>() {
        world.tank_shoot(id);
      }
    }

    let world_update_events = self.world.write().await.update(dt);
    events.extend(world_update_events);
    let state = self.world.read().await.get_world_state();
    (state, events, self.conns.clone())
  }
  //

  // io
  pub async fn connect(&self, tx: conn::Tx) -> u32 {
    self.conns.add(tx).await
  }

  pub async fn disconnect(&self, id: Id) {
    self.remove_player(id).await;
    self.conns.remove(id).await;
  }

  pub async fn add_player(&self, id: Id, name: String) {
    if self.conns.has(id).await {
      self.ops.write().await.push(Op::AddPlayer { name, id });
    }
  }

  pub async fn remove_player(&self, id: Id) {
    self.ops.write().await.push(Op::RemovePlayer { id });
  }

  pub async fn send_to(&self, id: Id, msg: Vec<u8>) {
    self.conns.send_to(id, msg).await
  }

  pub async fn upgrade_stat(&self, id: Id, stat_index: u8) {
    if let Some(tank) = self.world.write().await.tanks.get_mut(&id) {
      tank.upgrade_stat(stat_index);
    }
  }

  pub async fn update_player_input(&self, id: Id, new_pos: Vec2, new_angle: f32, shooting: bool) {
    if let Some(tank) = self.world.write().await.tanks.get_mut(&id) {
      tank.data.set_input(new_pos, new_angle, shooting);
    }
  }

  // getters
  pub async fn get_world_bounds(&self) -> Rect {
    self.world.read().await.bounds
  }

  pub fn get_max_players(&self) -> u32 {
    self.max_conns
  }

  pub async fn player_count(&self) -> u32 {
    self.world.read().await.tanks.len() as u32
  }
}
