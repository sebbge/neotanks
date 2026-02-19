use crate::types::{
  MouseInput, {Angle, Radians, Rect, Vec2},
};
use crate::{
  defs::{TankDef, tree::EvolveTree},
  entity::{Bullet, Shape, Tank},
};

mod settings;
pub use settings::WorldSettings;

mod sim;
pub use sim::{BulletUpdate, ShapeUpdate, TankUpdate};

use std::sync::{Arc, Mutex};
pub type Ids = Arc<Mutex<IdAllocator>>;

pub struct World {
  pub settings: WorldSettings,
  bounds: Rect,
  tree: &'static EvolveTree,

  ids: Ids,
  entities: Entities,
  sim: sim::Sim,
}
impl World {
  pub fn new(settings: WorldSettings, bounds: Rect, tree: &'static EvolveTree, ids: Ids) -> Self {
    Self {
      settings,
      bounds,
      tree,
      ids,
      entities: Entities::new(),
      sim: sim::Sim::new(256.0),
    }
  }

  fn add_shape(&mut self, mut shape: Shape) {
    if self.entities.shapes.len() >= self.settings.max_shapes {
      return;
    }

    shape.id = self.ids.lock().unwrap().alloc();
    shape.pos = self.safe_spawn_pos(shape.bbox.radius);
    self.entities.shapes.insert(shape.id, shape);
  }

  fn add_tank(&mut self, mut tank: Tank) -> (u32, String, Vec2) {
    let id = tank.id;

    self.entities.tanks.remove(&id);
    self.entities.bullets.retain(|_, b| b.owner_id != id);
    self.sim.delta.deaths.remove(&id);

    tank.pos = self.safe_spawn_pos(tank.bbox.radius);

    let name = tank.name.clone();
    let pos = tank.pos;
    self.entities.tanks.insert(id, tank);
    println!("Player {} joined", id);
    (id, name, pos)
  }

  fn remove_tank(&mut self, id: u32) -> Option<String> {
    self.entities.bullets.retain(|_, b| b.owner_id != id);
    self.sim.delta.deaths.remove(&id);

    let tank = self.entities.tanks.remove(&id);
    let name = tank.map(|t| t.data.name);
    if name.is_some() {
      println!("Player {} left", id);
    }
    name
  }

  fn safe_spawn_pos(&self, entity_radius: f32) -> Vec2 {
    let mut rng = rand::rng();
    let clearance = entity_radius * 2.5;
    let query_half = (clearance + entity_radius).max(256.0);

    for _ in 0..50 {
      let point = self.bounds.random_point(&mut rng, clearance);
      let query_rect = Rect::new(point - Vec2::splat(query_half), point + Vec2::splat(query_half));
      let nearby = self.sim.delta.grid.query(query_rect);

      if nearby.tanks.is_empty() {
        return point;
      }
    }

    self.bounds.random_point(&mut rng, clearance)
  }
  //

  pub async fn handle(&mut self, cmd: Command) -> Option<WorldEvent> {
    match cmd {
      Command::Input {
        id,
        mov: pos,
        angle,
        mouse,
      } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.input(pos, angle, mouse);
      }
      Command::AddShape { shape } => self.add_shape(shape),
      Command::Stat { id, stat } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.upgrade_stat(stat);
      }
      Command::Evolve { id, mid } => {
        let tank = self.entities.tanks.get(&id)?;
        let next = self.tree.spawn_from((tank.data.mid, mid), &tank.data)?;
        self.entities.tanks.insert(id, next);
      }
      Command::Add { tank } => {
        let (id, name, pos) = self.add_tank(tank);
        let (x, y) = pos.split();
        return Some(WorldEvent::Join { id, name, x, y });
      }
      Command::Connect { id } => {
        return Some(WorldEvent::Connect { id });
      }
      Command::Del { id } => {
        let name = self.remove_tank(id)?;
        return Some(WorldEvent::Leave { id, name });
      }
      Command::Disconnect { id } => {
        self.remove_tank(id);
        self.ids.lock().unwrap().free(id);
        self.sim.delta.cache.remove(&id);
        return None;
      }
    }
    None
  }

  pub fn simulate(&mut self, dt: f32) {
    self.sim.simulate(dt, &self.ids, &mut self.entities, &self.bounds)
  }

  pub fn build_full(&mut self, id: u32) -> sim::FullSnapshot<'_> {
    self.sim.delta.build_full(id, &self.entities)
  }

  pub fn build_delta(&mut self, id: u32) -> (sim::DeltaSnapshot<'_>, Option<(u32, sim::Death)>) {
    self.sim.delta.build_delta(id, &self.entities)
  }

  pub fn remove_cache(&mut self, id: u32) {
    self.sim.delta.cache.remove(&id);
  }

  pub fn resolve_death(&self, death: (u32, sim::Death)) -> Option<(u32, String, u32, String, u8, u32, u32)> {
    let (victim_id, (victim, killer)) = death;

    let (killer_id, killer_name) = match killer {
      sim::GridEntity::Tank(id) => {
        let tank = self.entities.tanks.get(&id)?;
        (tank.id, tank.name.clone())
      }
      sim::GridEntity::Shape(id) => {
        let shape = self.entities.shapes.get(&id)?;
        (shape.id, shape.name.clone())
      }
      sim::GridEntity::Bullet(id) => {
        let owner_id = self.entities.bullets.get(&id).map(|b| b.owner_id)?;
        let tank = self.entities.tanks.get(&owner_id)?;
        (tank.id, tank.name.clone())
      }
    };

    Some((killer_id, killer_name, victim_id, victim.name.clone(), victim.level, victim.xp, victim.kills))
  }

  //

  pub fn get_defs(&self) -> Vec<TankDef> {
    self.tree.defs()
  }
  pub fn get_bounds(&self) -> &Rect {
    &self.bounds
  }

  pub fn shape_count(&self) -> usize {
    self.entities.shapes.len()
  }
}

pub enum Command {
  Connect {
    id: u32,
  },
  Add {
    tank: Tank,
  },
  Del {
    id: u32,
  },
  Disconnect {
    id: u32,
  },
  Stat {
    id: u32,
    stat: u8,
  },
  Evolve {
    id: u32,
    mid: u16,
  },
  Input {
    id: u32,
    mov: Vec2,
    angle: Angle<Radians>,
    mouse: MouseInput,
  },
  AddShape {
    shape: Shape,
  },
}

pub enum WorldEvent {
  Connect { id: u32 },
  Join { id: u32, name: String, x: f32, y: f32 },
  Leave { id: u32, name: String },
}

use std::collections::{HashMap, VecDeque};

pub struct IdAllocator {
  generations: Vec<u32>,
  free_list: VecDeque<u32>,
}
impl IdAllocator {
  pub fn new() -> Self {
    Self {
      generations: Vec::new(),
      free_list: VecDeque::new(),
    }
  }

  pub fn alloc(&mut self) -> u32 {
    match self.free_list.pop_front() {
      Some(index) => {
        self.generations[index as usize] = self.generations[index as usize].wrapping_add(1);
        index
      }
      None => {
        let index = self.generations.len() as u32;
        self.generations.push(0);
        index
      }
    }
  }

  pub fn free(&mut self, index: u32) {
    if (index as usize) < self.generations.len() {
      self.free_list.push_back(index);
    }
  }

  pub fn generation_of(&self, index: u32) -> u32 {
    self.generations.get(index as usize).copied().unwrap_or(0)
  }
}
impl Default for IdAllocator {
  fn default() -> Self {
    Self::new()
  }
}

struct Entities {
  tanks: HashMap<u32, Tank>,
  bullets: HashMap<u32, Bullet>,
  shapes: HashMap<u32, Shape>,
}
impl Entities {
  fn new() -> Self {
    Self {
      tanks: HashMap::with_capacity(50),
      bullets: HashMap::with_capacity(500),
      shapes: HashMap::with_capacity(1000),
    }
  }
}
