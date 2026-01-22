#![allow(clippy::collapsible_if)]
use super::Entities;
use crate::entity::base::physics::CollideWith;
use crate::types::{Id, geo::Rect};

use std::collections::{HashMap, HashSet};

mod delta;
use delta::Delta;
pub use delta::{BulletUpdate, Death, DeltaSnapshot, FullSnapshot, GridEntity, ShapeUpdate, TankUpdate};

type Deaths = HashMap<Id, Death>;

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

  pub fn simulate(&mut self, dt: f32, entities: &mut Entities, bounds: &Rect) {
    entities.tanks.retain(|_, t| !t.is_dead());
    entities.shapes.retain(|_, s| !s.is_dead() || s.death_timer > 0.0);
    entities.bullets.retain(|_, b| !b.is_dead() || b.death_timer > 0.0);

    self.delta.update_and_refill(dt, entities, bounds);
    self.collide(entities);
  }

  fn collide(&mut self, entities: &mut Entities) {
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
            (GridEntity::Bullet(b), GridEntity::Shape(s)) => Self::coll_bullet_shape(b, s, entities),
            (GridEntity::Tank(t), GridEntity::Shape(s)) => Self::coll_tank_shape(t, s, entities, deaths),
            (GridEntity::Bullet(b), GridEntity::Tank(t)) => Self::coll_bullet_tank(b, t, entities, deaths),

            (GridEntity::Tank(t1), GridEntity::Tank(t2)) => Self::coll_tank_tank(t1, t2, entities, deaths),
            (GridEntity::Bullet(b1), GridEntity::Bullet(b2)) => Self::coll_bullet_bullet(b1, b2, entities),
            (GridEntity::Shape(s1), GridEntity::Shape(s2)) => Self::coll_shape_shape(s1, s2, entities),
            _ => {}
          }
        }
      }
    }
  }

  fn coll_bullet_shape(b_id: Id, s_id: Id, entities: &mut Entities) {
    let (Some(bullet), Some(shape)) = (entities.bullets.get_mut(&b_id), entities.shapes.get_mut(&s_id)) else {
      return;
    };

    if let Some((_bullet_died, shape_died)) = bullet.collide(shape) {
      if shape_died {
        if let Some(tank) = entities.tanks.get_mut(&bullet.owner_id) {
          tank.xp(shape.xp);
        }
      }
    }
  }

  fn coll_tank_shape(t_id: Id, s_id: Id, entities: &mut Entities, deaths: &mut Deaths) {
    let (Some(tank), Some(shape)) = (entities.tanks.get_mut(&t_id), entities.shapes.get_mut(&s_id)) else {
      return;
    };

    if let Some((tank_died, shape_died)) = tank.collide(shape) {
      if shape_died {
        tank.xp(shape.xp);
      }
      if tank_died {
        if let Some(victim) = entities.tanks.remove(&t_id) {
          deaths.insert(t_id, (victim, GridEntity::Shape(s_id)));
        }
      }
    }
  }

  fn coll_bullet_tank(b_id: Id, t_id: Id, entities: &mut Entities, deaths: &mut Deaths) {
    let owner_id = entities.bullets.get(&b_id).map(|b| b.owner_id);

    let (Some(bullet), Some(tank)) = (entities.bullets.get_mut(&b_id), entities.tanks.get_mut(&t_id)) else {
      return;
    };

    if let Some((_bullet_died, tank_died)) = bullet.collide(tank) {
      if tank_died {
        let xp_reward = 50 + (tank.level as u32 * 10);
        if let Some(owner_id) = owner_id {
          if let Some(killer) = entities.tanks.get_mut(&owner_id) {
            killer.xp(xp_reward);
          }
          if entities.tanks.contains_key(&owner_id) {
            if let Some(victim) = entities.tanks.remove(&t_id) {
              deaths.insert(t_id, (victim, GridEntity::Tank(owner_id)));
            }
          }
        }
      }
    }
  }

  fn coll_tank_tank(id1: Id, id2: Id, entities: &mut Entities, deaths: &mut Deaths) {
    let [Some(t1), Some(t2)] = entities.tanks.get_disjoint_mut([&id1, &id2]) else {
      return;
    };

    let Some((t1_died, t2_died)) = t1.collide(t2) else {
      return;
    };

    if t1_died {
      if let Some(victim) = entities.tanks.remove(&id1) {
        deaths.insert(id1, (victim, GridEntity::Tank(id2)));
      }
    }
    if t2_died {
      if let Some(victim) = entities.tanks.remove(&id2) {
        deaths.insert(id2, (victim, GridEntity::Tank(id1)));
      }
    }
  }

  fn coll_bullet_bullet(id1: Id, id2: Id, entities: &mut Entities) {
    let [Some(b1), Some(b2)] = entities.bullets.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    let _ = b1.collide(b2);
  }

  fn coll_shape_shape(id1: Id, id2: Id, entities: &mut Entities) {
    let [Some(s1), Some(s2)] = entities.shapes.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    let _ = s1.collide(s2);
  }
}
