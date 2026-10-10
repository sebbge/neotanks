use super::Entities;
use crate::entity::Tank;
use crate::types::Rect;

mod grid;
pub use grid::{GridEntity, GridEntry, SpatialGrid, Visible};

mod perception;
pub use perception::{Perception, SeenBullet, SeenShape, SeenTank};

mod step;
pub use step::Step;

use rustc_hash::FxHashMap;

pub type Death = (Tank, GridEntity);
type Deaths = FxHashMap<u32, Death>;

pub(super) struct Sim {
  pub grid: SpatialGrid,
  pub deaths: Deaths,
  perception: Perception,
  dead_ids: Vec<u32>,
}
impl Sim {
  pub(super) fn new(cell_size: f32, bounds: Rect) -> Self {
    Self {
      grid: SpatialGrid::new(cell_size, bounds),
      deaths: Deaths::default(),
      perception: Perception::new(bounds),
      dead_ids: Vec::new(),
    }
  }

  pub(super) fn simulate(&mut self, σ: &Step, ids: &crate::Ids, entities: &mut Entities) {
    self.dead_ids.clear();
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

    self.collide(entities);
    self.perception.rebuild(entities);
    self.update_and_refill(σ, ids, entities);
  }

  fn update_and_refill(&mut self, σ: &Step, ids: &crate::Ids, entities: &mut Entities) {
    use crate::entity::Updatable;

    self.grid.clear();

    {
      let tanks = &mut entities.tanks;
      let bullets = &mut entities.bullets;
      for tank in tanks.values_mut() {
        tank.prev_pos = tank.pos;
        tank.update(σ, &self.perception);
        self.grid.add_tank(tank.id, tank.pos, tank.bbox.radius);
        for bullet in tank.shoot(ids) {
          bullets.insert(bullet.id, bullet);
        }
      }
    }

    for bullet in entities.bullets.values_mut() {
      let owner = entities.tanks.get(&bullet.owner_id);
      if bullet.weak && owner.is_none() {
        bullet.health = 0.0;
      }

      let i = owner.map(|t| t.i_mouse).unwrap_or_default();
      bullet.prev_pos = bullet.pos;
      bullet.update(σ, &i);
      self.grid.add_bullet(bullet.id, bullet.pos, bullet.bbox.radius);
    }

    for shape in entities.shapes.values_mut() {
      shape.prev_pos = shape.pos;
      shape.update(σ, &());
      self.grid.add_shape(shape.id, shape.pos, shape.bbox.radius);
    }
  }

  fn collide(&mut self, entities: &mut Entities) {
    let deaths = &mut self.deaths;
    self.grid.for_each_pair(|e1, e2| {
      let (p1, p2) = if e1 < e2 { (e1, e2) } else { (e2, e1) };
      match (p1, p2) {
        (GridEntity::Bullet(b), GridEntity::Shape(s)) => Self::coll_bullet_shape(b, s, entities),
        (GridEntity::Tank(t), GridEntity::Shape(s)) => Self::coll_tank_shape(t, s, entities, deaths),
        (GridEntity::Bullet(b), GridEntity::Tank(t)) => Self::coll_bullet_tank(b, t, entities, deaths),

        (GridEntity::Tank(t1), GridEntity::Tank(t2)) => Self::coll_tank_tank(t1, t2, entities, deaths),
        (GridEntity::Bullet(b1), GridEntity::Bullet(b2)) => Self::coll_bullet_bullet(b1, b2, entities),
        (GridEntity::Shape(s1), GridEntity::Shape(s2)) => Self::coll_shape_shape(s1, s2, entities),
        _ => {}
      }
    });
  }

  fn coll_bullet_shape(b_id: u32, s_id: u32, entities: &mut Entities) {
    use crate::entity::CollideWith;
    let (Some(bullet), Some(shape)) = (entities.bullets.get_mut(&b_id), entities.shapes.get_mut(&s_id)) else {
      return;
    };

    let Some((_, shape_died)) = bullet.collide(shape) else {
      return;
    };

    if shape_died && let Some(tank) = entities.tanks.get_mut(&bullet.owner_id) {
      tank.xp(shape.xp);
    }
  }

  fn coll_tank_shape(t_id: u32, s_id: u32, entities: &mut Entities, deaths: &mut Deaths) {
    use crate::entity::CollideWith;
    let (Some(tank), Some(shape)) = (entities.tanks.get_mut(&t_id), entities.shapes.get_mut(&s_id)) else {
      return;
    };

    let Some((tank_died, shape_died)) = tank.collide(shape) else {
      return;
    };

    if shape_died {
      tank.xp(shape.xp);
    }
    if tank_died && let Some(victim) = entities.tanks.remove(&t_id) {
      deaths.insert(t_id, (victim, GridEntity::Shape(s_id)));
    }
  }

  fn coll_bullet_tank(b_id: u32, t_id: u32, entities: &mut Entities, deaths: &mut Deaths) {
    use crate::entity::CollideWith;
    let (Some(bullet), Some(tank)) = (entities.bullets.get_mut(&b_id), entities.tanks.get_mut(&t_id)) else {
      return;
    };

    let Some((_, tank_died)) = bullet.collide(tank) else {
      return;
    };

    if tank_died {
      let xp_reward = 50 + (tank.level as u32 * 10);
      if let Some(killer) = entities.tanks.get_mut(&bullet.owner_id) {
        killer.xp(xp_reward);
        killer.kills += 1;
      }

      if let Some(victim) = entities.tanks.remove(&t_id) {
        deaths.insert(t_id, (victim, GridEntity::Tank(bullet.owner_id)));
      }
    }
  }

  fn coll_tank_tank(id1: u32, id2: u32, entities: &mut Entities, deaths: &mut Deaths) {
    use crate::entity::CollideWith;

    let [Some(t1), Some(t2)] = entities.tanks.get_disjoint_mut([&id1, &id2]) else {
      return;
    };

    let Some((t1_died, t2_died)) = t1.collide(t2) else {
      return;
    };

    if t1_died && !t2_died {
      t2.kills += 1;
    }
    if t2_died && !t1_died {
      t1.kills += 1;
    }

    if t1_died && let Some(victim) = entities.tanks.remove(&id1) {
      deaths.insert(id1, (victim, GridEntity::Tank(id2)));
    }
    if t2_died && let Some(victim) = entities.tanks.remove(&id2) {
      deaths.insert(id2, (victim, GridEntity::Tank(id1)));
    }
  }

  fn coll_bullet_bullet(id1: u32, id2: u32, entities: &mut Entities) {
    use crate::entity::CollideWith;
    let [Some(b1), Some(b2)] = entities.bullets.get_disjoint_mut([&id1, &id2]) else {
      return;
    };

    b1.collide(b2);
  }

  fn coll_shape_shape(id1: u32, id2: u32, entities: &mut Entities) {
    use crate::entity::CollideWith;
    let [Some(s1), Some(s2)] = entities.shapes.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    s1.collide(s2);
  }
}
