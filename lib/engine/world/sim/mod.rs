use super::Entities;
use crate::entity::{Tank, bullet::BulletCtx};
use crate::types::Rect;

mod collide;
mod upkeep;

mod ctx;
pub use ctx::{Ctx, Effect, Effects, SimEvent};

mod grid;
pub use grid::{GridEntity, GridEntry, SpatialGrid, Visible};

mod perception;
pub use perception::{Perception, SeenBullet, SeenShape, SeenTank};

mod step;
pub use step::Step;

use rustc_hash::{FxHashMap, FxHashSet};

pub type Death = (Tank, GridEntity);
type Deaths = FxHashMap<u32, Death>;

pub(super) struct Sim {
  pub grid: SpatialGrid,
  pub deaths: Deaths,
  pub events: Vec<SimEvent>,
  pub vanished: FxHashSet<GridEntity>,
  perception: Perception,
  effects: Effects,
  dead_ids: Vec<u32>,
}
impl Sim {
  const CELL_SIZE: f32 = 256.0;

  pub(super) fn new(bounds: Rect) -> Self {
    Self {
      grid: SpatialGrid::new(Self::CELL_SIZE, bounds),
      deaths: Deaths::default(),
      events: Vec::new(),
      vanished: FxHashSet::default(),
      perception: Perception::new(bounds),
      effects: Effects::default(),
      dead_ids: Vec::new(),
    }
  }

  pub(super) fn simulate(&mut self, σ: &Step, ids: &crate::Ids, entities: &mut Entities) {
    self.dead_ids.clear();
    self.events.clear();
    self.dead_ids.extend(entities.bullets.values().filter(|b| b.is_dead()).map(|b| b.id));
    self.dead_ids.extend(entities.shapes.values().filter(|s| s.is_dead()).map(|s| s.id));

    entities.tanks.retain(|_, t| !t.is_dead());
    entities.shapes.retain(|_, s| !s.is_dead());
    entities.bullets.retain(|_, b| !b.is_dead());

    {
      let mut alloc = ids.lock().unwrap();
      for &id in &self.dead_ids {
        alloc.free(id);
      }
    }

    self.collide(σ.rules, entities);
    self.guard_bases(σ, entities);
    self.apply_effects(ids, entities);
    self.perception.rebuild(entities);
    Self::count_alive_bullets(entities);
    self.update_and_refill(σ, ids, entities);
    self.apply_effects(ids, entities);
  }

  fn update_and_refill(&mut self, σ: &Step, ids: &crate::Ids, entities: &mut Entities) {
    use crate::entity::Updatable;

    self.grid.clear();

    {
      let tanks = &mut entities.tanks;
      let bullets = &mut entities.bullets;
      let mut ctx = Ctx { σ, world: &self.perception, fx: &mut self.effects };
      for tank in tanks.values_mut() {
        tank.prev_pos = tank.pos;
        tank.update(&mut ctx);
        if !tank.traits.ghost {
          self.grid.add_tank(tank.id, tank.pos, tank.bbox.radius);
        }
        for bullet in tank.shoot(ids) {
          bullets.insert(bullet.id, bullet);
        }
      }
    }

    for bullet in entities.bullets.values_mut() {
      let owner = entities.tanks.get(&bullet.owner_id);
      if owner.is_none() && (bullet.weak || !σ.rules.posthumous_bullets) {
        bullet.health = 0.0;
      }

      let mut ctx = BulletCtx { σ, world: &self.perception, fx: &mut self.effects, owner: owner.map(Tank::owner) };
      bullet.prev_pos = bullet.pos;
      bullet.update(&mut ctx);
      self.grid.add_bullet(bullet.id, bullet.pos, bullet.bbox.radius);
    }

    let mut ctx = Ctx { σ, world: &self.perception, fx: &mut self.effects };
    for shape in entities.shapes.values_mut() {
      shape.prev_pos = shape.pos;
      shape.update(&mut ctx);
      self.grid.add_shape(shape.id, shape.pos, shape.bbox.radius);
    }
  }
}
