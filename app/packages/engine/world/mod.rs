use crate::entity::{Bullet, Entity, Shape, Tank};
use crate::types::{Rect, Team, Vec2};

pub mod sim;
pub use sim::{Ctx, Death, Effect, Effects, GridEntity, SimEvent, Visible};

pub mod rules;
use rules::{Base, Fixture, GameMode, Leaderboard, WorldRules, defs::TankDef};

mod command;
pub use command::{Tweak, WorldCommand, WorldEvent};

mod ids;
pub use ids::{IdAllocator, Ids};

mod bases;
mod spawn;

pub type ShapeSpawner = fn(pos: Vec2, arena: &Rect) -> Shape;

pub struct World {
  arena: Rect,
  mode: &'static GameMode,

  ids: Ids,
  entities: Entities,
  sim: sim::Sim,
  leaderboard: Leaderboard,
  teams: FxHashMap<u32, Team>,
  respawns: FxHashMap<u32, u32>,
  bases: Vec<Base>,
  bases_version: u32,
  fixtures: Vec<Fixture>,
  locked: bool,
}
impl World {
  pub fn new(mode: &'static GameMode) -> Self {
    let arena = Rect::square(mode.arena);
    let layout = (mode.layout)();
    Self {
      arena,
      mode,
      ids: IdAllocator::new(),
      entities: Entities::new(&mode.rules),
      sim: sim::Sim::new(arena),
      leaderboard: Leaderboard::default(),
      teams: FxHashMap::default(),
      respawns: FxHashMap::default(),
      bases: layout.bases,
      bases_version: 0,
      fixtures: layout.fixtures,
      locked: false,
    }
  }

  pub fn lock(&mut self) {
    self.locked = true;
  }

  pub fn alive_players(&self) -> usize {
    self.tanks().filter(|t| t.traits.ranked).count()
  }

  pub fn leader(&self) -> Option<&Tank> {
    self.leaderboard.entries.first().and_then(|e| self.tank(e.id))
  }

  #[inline]
  pub fn mode(&self) -> &'static GameMode {
    self.mode
  }

  #[inline]
  pub fn rules(&self) -> &'static WorldRules {
    &self.mode.rules
  }

  pub fn simulate(&mut self, dt: f32) {
    let state =
      sim::Step { rules: &self.mode.rules, bounds: &self.arena, bases: &self.bases, tree: self.mode.tree, dt };
    self.sim.simulate(&state, &self.ids, &mut self.entities);
    self.sync_bases();

    let evolutions: Vec<(u32, u16)> =
      self.entities.tanks.values_mut().filter_map(|t| t.requests.evolve.take().map(|mid| (t.id, mid))).collect();
    for (id, mid) in evolutions {
      self.evolve(id, mid);
    }

    let ranked = self.entities.tanks.values().filter(|t| t.traits.ranked);
    self.leaderboard.refresh(ranked, self.mode.rules.leaderboard_size);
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

  pub fn bullets(&self) -> impl Iterator<Item = &Bullet> {
    self.entities.bullets.values()
  }

  pub fn shapes(&self) -> impl Iterator<Item = &Shape> {
    self.entities.shapes.values()
  }

  pub fn entity(&self, key: GridEntity) -> Option<&Entity> {
    match key {
      GridEntity::Tank(id) => self.tank(id).map(|t| &t.base),
      GridEntity::Bullet(id) => self.bullet(id).map(|b| &b.base),
      GridEntity::Shape(id) => self.shape(id).map(|s| &s.base),
      GridEntity::Base(_) => None,
    }
  }

  pub fn vanished(&self, key: GridEntity) -> bool {
    self.sim.vanished.contains(&key)
  }

  pub fn clear_vanished(&mut self) {
    self.sim.vanished.clear();
  }

  pub fn events(&self) -> &[SimEvent] {
    &self.sim.events
  }

  pub fn take_deaths(&mut self, out: &mut Vec<(u32, sim::Death)>) {
    let rules = &self.mode.rules;
    for (id, death) in self.sim.deaths.drain() {
      self.respawns.insert(id, rules.respawn_xp(death.0.xp));
      out.push((id, death));
    }
  }

  pub fn killer_name(&self, killer: GridEntity) -> Option<String> {
    match killer {
      GridEntity::Tank(id) => self.tank(id).map(|t| t.name.clone()),
      GridEntity::Shape(id) => self.shape(id).map(|s| s.name.clone()),
      GridEntity::Bullet(id) => self.bullet(id).and_then(|b| self.tank(b.owner_id)).map(|t| t.name.clone()),
      GridEntity::Base(idx) => self.base(idx).map(|b| b.name.to_string()),
    }
  }

  //

  pub fn defs(&self) -> Vec<TankDef> {
    self.mode.tree.defs()
  }
  pub fn bounds(&self) -> &Rect {
    &self.arena
  }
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

use rustc_hash::FxHashMap;

struct Entities {
  tanks: FxHashMap<u32, Tank>,
  bullets: FxHashMap<u32, Bullet>,
  shapes: FxHashMap<u32, Shape>,
}
impl Entities {
  const BULLET_CAPACITY: usize = 500;

  fn new(rules: &WorldRules) -> Self {
    Self {
      tanks: FxHashMap::with_capacity_and_hasher(rules.max_players as usize, Default::default()),
      bullets: FxHashMap::with_capacity_and_hasher(Self::BULLET_CAPACITY, Default::default()),
      shapes: FxHashMap::with_capacity_and_hasher(rules.max_shapes, Default::default()),
    }
  }
}
