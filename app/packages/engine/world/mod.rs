use crate::entity::{Bullet, Entity, Shape, Tank};
use crate::types::{Rect, Vec2};
use std::sync::{Arc, Mutex};

pub mod sim;
pub use sim::{Death, GridEntity, Visible};

pub mod rules;
use rules::{Leaderboard, WorldRules, defs::TankDef, tree::EvolveTree};

mod command;
pub use command::WorldCommand;

pub type Ids = Arc<Mutex<IdAllocator>>;

pub struct WorldManager {
  arena: Rect,
  pub rules: WorldRules,
  tree: EvolveTree,
  shapes: fn() -> Shape,

  ids: Ids,
  entities: Entities,
  sim: sim::Sim,
  leaderboard: Leaderboard,
}
impl WorldManager {
  pub fn new(arena: Rect, rules: WorldRules, tree: EvolveTree, shapes: fn() -> Shape, ids: Ids) -> Self {
    let sim = sim::Sim::new(256.0, arena);
    let entities = Entities::new(&rules);
    Self { arena, rules, tree, shapes, ids, entities, sim, leaderboard: Leaderboard::default() }
  }

  fn safe_spawn_pos(&self, entity_radius: f32) -> Vec2 {
    let mut rng = rand::rng();
    let clearance = entity_radius * 2.5;
    let query_half = (clearance + entity_radius).max(256.0);

    for _ in 0..50 {
      let point = self.arena.random_point(&mut rng, clearance);
      let query_rect = Rect::new(point - Vec2::splat(query_half), point + Vec2::splat(query_half));
      let nearby = self.sim.grid.query(query_rect);

      if nearby.tanks.is_empty() {
        return point;
      }
    }

    self.arena.random_point(&mut rng, clearance)
  }

  pub async fn fill_shapes(&mut self) {
    let deficit = self.rules.max_shapes.saturating_sub(self.entities.shapes.len());
    for _ in 0..deficit {
      let shape = (self.shapes)();
      let _ = self.handle(WorldCommand::AddShape { shape }).await;
    }
  }
  //

  fn add_shape(&mut self, mut shape: Shape) {
    if self.entities.shapes.len() >= self.rules.max_shapes {
      return;
    }

    {
      let mut ids = self.ids.lock().unwrap();
      shape.id = ids.alloc();
      shape.serial = ids.next_serial();
    }
    shape.pos = self.safe_spawn_pos(shape.bbox.radius);
    shape.prev_pos = shape.pos;
    self.entities.shapes.insert(shape.id, shape);
  }

  fn add_tank(&mut self, mut tank: Tank) -> (u32, String, Vec2) {
    let id = tank.id;

    self.entities.tanks.remove(&id);
    self.entities.bullets.retain(|_, b| b.owner_id != id);
    self.sim.deaths.remove(&id);

    tank.pos = self.safe_spawn_pos(tank.bbox.radius);
    tank.prev_pos = tank.pos;
    tank.serial = self.ids.lock().unwrap().next_serial();

    let name = tank.name.clone();
    let pos = tank.pos;
    self.entities.tanks.insert(id, tank);
    // println!("Player {} joined", id);
    (id, name, pos)
  }

  fn remove_tank(&mut self, id: u32) -> Option<String> {
    self.entities.bullets.retain(|_, b| b.owner_id != id);
    self.sim.deaths.remove(&id);

    let tank = self.entities.tanks.remove(&id);
    let name = tank.map(|t| t.data.name);
    // if name.is_some() {
    //   println!("Player {} left", id);
    // }
    name
  }

  pub async fn handle(&mut self, cmd: WorldCommand) -> Option<WorldEvent> {
    match cmd {
      WorldCommand::Input { id, mov, aim, left, right } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.input(mov, aim, left, right);
      }
      WorldCommand::AddShape { shape } => self.add_shape(shape),
      WorldCommand::Stat { id, stat } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.upgrade_stat(stat);
      }
      WorldCommand::Evolve { id, mid } => {
        let tank = self.entities.tanks.get(&id)?;
        let mut next = self.tree.spawn_from((tank.data.mid, mid), &tank.data)?;
        next.inherit_stats(&tank.stats());
        self.entities.tanks.insert(id, next);
      }
      WorldCommand::SetLevel { id, level } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.set_level(level);
      }
      WorldCommand::Add { tank } => {
        let (id, name, pos) = self.add_tank(*tank);
        let (x, y) = pos.split();
        return Some(WorldEvent::Join { id, name, x, y });
      }
      WorldCommand::Del { id } => {
        let name = self.remove_tank(id)?;
        return Some(WorldEvent::Leave { id, name });
      }
    }
    None
  }

  pub fn simulate(&mut self, dt: f32) {
    let state = sim::Step { settings: &self.rules, bounds: &self.arena, tree: &self.tree, dt };
    self.sim.simulate(&state, &self.ids, &mut self.entities);
    self.leaderboard.refresh(self.entities.tanks.values(), self.rules.leaderboard_size);
  }

  pub fn leaderboard(&self) -> &Leaderboard {
    &self.leaderboard
  }

  pub fn query(&self, rect: Rect, out: &mut Visible) {
    out.clear();
    self.sim.grid.query_into(rect, out);
    let e = &self.entities;
    out.tanks.retain(|id| e.tanks.get(id).is_some_and(|t| rect.overlaps_circle(t.pos, t.bbox.radius)));
    out.bullets.retain(|id| e.bullets.get(id).is_some_and(|b| rect.overlaps_circle(b.pos, b.bbox.radius)));
    out.shapes.retain(|id| e.shapes.get(id).is_some_and(|s| rect.overlaps_circle(s.pos, s.bbox.radius)));
  }

  #[inline]
  pub fn tank(&self, id: u32) -> Option<&Tank> {
    self.entities.tanks.get(&id)
  }

  #[inline]
  pub fn bullet(&self, id: u32) -> Option<&Bullet> {
    self.entities.bullets.get(&id)
  }

  #[inline]
  pub fn shape(&self, id: u32) -> Option<&Shape> {
    self.entities.shapes.get(&id)
  }

  pub fn tanks(&self) -> impl Iterator<Item = &Tank> {
    self.entities.tanks.values()
  }

  pub fn entity(&self, key: GridEntity) -> Option<&Entity> {
    match key {
      GridEntity::Tank(id) => self.tank(id).map(|t| &t.base),
      GridEntity::Bullet(id) => self.bullet(id).map(|b| &b.base),
      GridEntity::Shape(id) => self.shape(id).map(|s| &s.base),
    }
  }

  pub fn take_deaths(&mut self, out: &mut Vec<(u32, sim::Death)>) {
    out.extend(self.sim.deaths.drain());
  }

  pub fn killer_name(&self, killer: GridEntity) -> Option<String> {
    match killer {
      GridEntity::Tank(id) => self.tank(id).map(|t| t.name.clone()),
      GridEntity::Shape(id) => self.shape(id).map(|s| s.name.clone()),
      GridEntity::Bullet(id) => self.bullet(id).and_then(|b| self.tank(b.owner_id)).map(|t| t.name.clone()),
    }
  }

  //

  pub fn defs(&self) -> Vec<TankDef> {
    self.tree.defs()
  }
  pub fn bounds(&self) -> &Rect {
    &self.arena
  }
}

pub trait World: Send + Sync + 'static {
  fn get(&self) -> &WorldManager;
  fn get_mut(&mut self) -> &mut WorldManager;
}

pub struct View;
impl View {
  const BASE_WIDTH: f32 = 1920.0;
  const BASE_HEIGHT: f32 = 1080.0;
  pub const SPECTATE_FOV: f32 = 0.37;

  pub fn rect(center: Vec2, fov: f32) -> Rect {
    let half = Vec2::new(Self::BASE_WIDTH / fov / 1.5, Self::BASE_HEIGHT / fov / 1.5);
    Rect::new(center - half, center + half)
  }
}

pub enum WorldEvent {
  Join { id: u32, name: String, x: f32, y: f32 },
  Leave { id: u32, name: String },
}

use rustc_hash::FxHashMap;
use std::collections::VecDeque;

pub struct IdAllocator {
  generations: Vec<u32>,
  free_list: VecDeque<u32>,
  serial: u32,
}
impl IdAllocator {
  pub fn new() -> Arc<Mutex<Self>> {
    Arc::new(Mutex::new(Self { generations: Vec::new(), free_list: VecDeque::new(), serial: 0 }))
  }

  pub fn next_serial(&mut self) -> u32 {
    self.serial = self.serial.wrapping_add(1);
    self.serial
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

struct Entities {
  tanks: FxHashMap<u32, Tank>,
  bullets: FxHashMap<u32, Bullet>,
  shapes: FxHashMap<u32, Shape>,
}
impl Entities {
  fn new(rules: &WorldRules) -> Self {
    Self {
      tanks: FxHashMap::with_capacity_and_hasher(rules.max_players as usize, Default::default()),
      bullets: FxHashMap::with_capacity_and_hasher(500, Default::default()), //todo: 1000?
      shapes: FxHashMap::with_capacity_and_hasher(rules.max_shapes, Default::default()),
    }
  }
}
