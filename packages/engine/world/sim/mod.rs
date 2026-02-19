use super::Entities;
use crate::types::Rect;

mod delta;
use delta::Delta;
pub use delta::{BulletUpdate, Death, DeltaSnapshot, FullSnapshot, GridEntity, ShapeUpdate, TankUpdate};

use std::collections::{HashMap, HashSet};

type Deaths = HashMap<u32, Death>;

pub struct Sim {
  pub delta: Delta,
  seen_pairs: HashSet<(GridEntity, GridEntity)>,
}

impl Sim {
  pub fn new(cell_size: f32) -> Self {
    Self {
      delta: Delta::new(cell_size),
      seen_pairs: HashSet::new(),
    }
  }

  pub fn simulate(&mut self, dt: f32, ids: &crate::Ids, entities: &mut Entities, bounds: &Rect) {
    let dead_bullets: Vec<u32> =
      entities.bullets.values().filter(|b| b.is_dead() && b.t_death <= 0.0).map(|b| b.id).collect();
    let dead_shapes: Vec<u32> =
      entities.shapes.values().filter(|s| s.is_dead() && s.t_death <= 0.0).map(|s| s.id).collect();

    entities.tanks.retain(|_, t| !t.is_dead());
    entities.shapes.retain(|_, s| !s.is_dead() || s.t_death > 0.0);
    entities.bullets.retain(|_, b| !b.is_dead() || b.t_death > 0.0);

    {
      let mut alloc = ids.lock().unwrap();
      for id in dead_bullets {
        alloc.free(id);
      }
      for id in dead_shapes {
        alloc.free(id);
      }
    }

    self.collide(entities, dt);
    self.delta.update_and_refill(ids, entities, bounds, dt);
  }

  fn collide(&mut self, entities: &mut Entities, dt: f32) {
    self.seen_pairs.clear();
    let seen = &mut self.seen_pairs;

    let deaths = &mut self.delta.deaths;
    for cell in self.delta.grid.cells() {
      for a in 0..cell.len() {
        let e1 = cell[a];
        for e2 in cell.iter().skip(a + 1).copied() {
          let (p1, p2) = if e1 < e2 { (e1, e2) } else { (e2, e1) };
          if !seen.insert((p1, p2)) {
            continue;
          }

          match (p1, p2) {
            (GridEntity::Bullet(b), GridEntity::Shape(s)) => Self::coll_bullet_shape(b, s, entities, dt),
            (GridEntity::Tank(t), GridEntity::Shape(s)) => Self::coll_tank_shape(t, s, entities, deaths, dt),
            (GridEntity::Bullet(b), GridEntity::Tank(t)) => Self::coll_bullet_tank(b, t, entities, deaths, dt),

            (GridEntity::Tank(t1), GridEntity::Tank(t2)) => Self::coll_tank_tank(t1, t2, entities, deaths, dt),
            (GridEntity::Bullet(b1), GridEntity::Bullet(b2)) => Self::coll_bullet_bullet(b1, b2, entities, dt),
            (GridEntity::Shape(s1), GridEntity::Shape(s2)) => Self::coll_shape_shape(s1, s2, entities, dt),
            _ => {}
          }
        }
      }
    }
  }

  fn coll_bullet_shape(b_id: u32, s_id: u32, entities: &mut Entities, dt: f32) {
    use crate::entity::CollideWith;
    let (Some(bullet), Some(shape)) = (entities.bullets.get_mut(&b_id), entities.shapes.get_mut(&s_id)) else {
      return;
    };

    let Some((_, shape_died)) = bullet.collide(shape, dt) else {
      return;
    };

    if shape_died && let Some(tank) = entities.tanks.get_mut(&bullet.owner_id) {
      tank.xp(shape.xp);
    }
  }

  fn coll_tank_shape(t_id: u32, s_id: u32, entities: &mut Entities, deaths: &mut Deaths, dt: f32) {
    use crate::entity::CollideWith;
    let (Some(tank), Some(shape)) = (entities.tanks.get_mut(&t_id), entities.shapes.get_mut(&s_id)) else {
      return;
    };

    let Some((tank_died, shape_died)) = tank.collide(shape, dt) else {
      return;
    };

    if shape_died {
      tank.xp(shape.xp);
    }
    if tank_died && let Some(victim) = entities.tanks.remove(&t_id) {
      deaths.insert(t_id, (victim, GridEntity::Shape(s_id)));
    }
  }

  fn coll_bullet_tank(b_id: u32, t_id: u32, entities: &mut Entities, deaths: &mut Deaths, dt: f32) {
    use crate::entity::CollideWith;
    let (Some(bullet), Some(tank)) = (entities.bullets.get_mut(&b_id), entities.tanks.get_mut(&t_id)) else {
      return;
    };

    let Some((_, tank_died)) = bullet.collide(tank, dt) else {
      return;
    };

    if tank_died {
      let xp_reward = 50 + (tank.level as u32 * 10);
      if let Some(killer) = entities.tanks.get_mut(&bullet.owner_id) {
        killer.xp(xp_reward);
      }

      if let Some(victim) = entities.tanks.remove(&t_id) {
        deaths.insert(t_id, (victim, GridEntity::Tank(bullet.owner_id)));
      }
    }
  }

  fn coll_tank_tank(id1: u32, id2: u32, entities: &mut Entities, deaths: &mut Deaths, dt: f32) {
    use crate::entity::CollideWith;

    let [Some(t1), Some(t2)] = entities.tanks.get_disjoint_mut([&id1, &id2]) else {
      return;
    };

    let Some((t1_died, t2_died)) = t1.collide(t2, dt) else {
      return;
    };

    if t1_died && let Some(victim) = entities.tanks.remove(&id1) {
      deaths.insert(id1, (victim, GridEntity::Tank(id2)));
    }
    if t2_died && let Some(victim) = entities.tanks.remove(&id2) {
      deaths.insert(id2, (victim, GridEntity::Tank(id1)));
    }
  }

  fn coll_bullet_bullet(id1: u32, id2: u32, entities: &mut Entities, dt: f32) {
    use crate::entity::CollideWith;
    let [Some(b1), Some(b2)] = entities.bullets.get_disjoint_mut([&id1, &id2]) else {
      return;
    };

    b1.collide(b2, dt);
  }

  fn coll_shape_shape(id1: u32, id2: u32, entities: &mut Entities, dt: f32) {
    use crate::entity::CollideWith;
    let [Some(s1), Some(s2)] = entities.shapes.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    s1.collide(s2, dt);
  }
}
