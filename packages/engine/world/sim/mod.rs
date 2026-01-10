use super::Entities;
use crate::types::geo::Rect;

use std::collections::HashSet;

mod delta;
use delta::Delta;
pub use delta::{BulletUpdate, Death, DeltaSnapshot, Entity, FullSnapshot, ShapeUpdate, TankUpdate};

pub struct Sim {
  pub delta: Delta,
  seen_pairs: HashSet<(u32, u32)>,
}
impl Sim {
  pub fn new(cell_size: f32) -> Self {
    Self {
      delta: Delta::new(cell_size),
      seen_pairs: HashSet::new(),
    }
  }

  pub fn simulate(&mut self, dt: f32, entities: &mut Entities, bounds: &Rect) {
    self.delta.update_and_refill(dt, entities, bounds);
    self.collide_shape_shape(entities);
    self.collide_bullet_tank(entities);
    self.collide_bullet_shape(entities);
    self.colllide_tank_shape(entities);
    self.collide_tank_tank(entities);
  }

  fn collide_shape_shape(&mut self, entities: &mut Entities) {
    self.seen_pairs.clear();
    let grid = &self.delta.grid;
    let seen = &mut self.seen_pairs;

    for cell in grid.cells() {
      for a in 0..cell.len() {
        let entity = &cell[a];
        let id1 = match entity {
          delta::Entity::Shape(id) => id,
          _ => continue,
        };

        for entity in cell.iter().skip(a + 1) {
          let id2 = match entity {
            delta::Entity::Shape(id) => id,
            _ => continue,
          };

          let id1 = *id1;
          let id2 = *id2;
          let (small, large) = if id1 < id2 { (id1, id2) } else { (id2, id1) };
          if !seen.insert((small, large)) {
            continue;
          }
          //

          let (p1, r1, m1, v1) = {
            let s = &entities.shapes[&id1];
            (s.pos, s.hitbox_radius(), *s.mass, s.vel)
          };
          let (p2, r2, m2, v2) = {
            let s = &entities.shapes[&id2];
            (s.pos, s.hitbox_radius(), *s.mass, s.vel)
          };

          let delta = p2 - p1;
          let dist_sq = delta.length_squared();
          let min_dist = r1 + r2;

          if dist_sq == 0.0 || dist_sq >= min_dist * min_dist {
            continue;
          }

          // normal
          let dist = dist_sq.sqrt();
          let normal = delta / dist;
          let overlap = min_dist - dist;

          //
          let inv_mass_sum = m1 + m2;
          if inv_mass_sum > 0.0 {
            let percent = 0.4;
            let correction = normal * (overlap * percent / inv_mass_sum);

            if let Some(s1) = entities.shapes.get_mut(&id1) {
              s1.pos -= correction * m1;
            }
            if let Some(s2) = entities.shapes.get_mut(&id2) {
              s2.pos += correction * m2;
            }
          }

          let rel_vel = v2 - v1;
          let vel_along_normal = rel_vel.dot(normal);

          if vel_along_normal > 0.0 {
            continue;
          }

          let restitution = 0.2;
          let j = -(1.0 + restitution) * vel_along_normal / inv_mass_sum.max(1e-6);
          let impulse = normal * j;

          if let Some(s1) = entities.shapes.get_mut(&id1) {
            s1.vel -= impulse * m1;
          }
          if let Some(s2) = entities.shapes.get_mut(&id2) {
            s2.vel += impulse * m2;
          }
        }
      }
    }
  }

  fn collide_bullet_tank(&mut self, entities: &mut Entities) {
    for cell in self.delta.grid.cells() {
      for a in 0..cell.len() {
        let entity = &cell[a];
        let bullet_id = match entity {
          Entity::Bullet(id) => id,
          _ => continue,
        };

        let bullet = match entities.bullets.get_mut(bullet_id) {
          Some(b) if b.can_collide() && b.health > 0.0 => b,
          _ => continue,
        };

        for entity in cell.iter() {
          let tank_id = match entity {
            Entity::Tank(id) => id,
            _ => continue,
          };

          if bullet.owner_id == *tank_id {
            continue;
          }

          let (hit, tank_level) = {
            let tank = match entities.tanks.get(tank_id) {
              Some(t) => t,
              None => continue,
            };

            if !bullet.hits(tank.pos, tank.bbox.radius) {
              continue;
            }

            (true, tank.level)
          };

          if !hit {
            continue;
          }

          //
          bullet.hit(1.0);

          let tank_died = if let Some(tank) = entities.tanks.get_mut(tank_id) {
            tank.take_damage(bullet.damage)
          } else {
            false
          };

          if tank_died {
            let xp_reward = 50 + (tank_level as u32 * 10);

            if let Some(killer) = entities.tanks.get_mut(&bullet.owner_id) {
              killer.xp(xp_reward);
              self.delta.deaths.insert(*tank_id, Entity::Tank(killer.id));
            }
          }

          if bullet.health <= 0.0 {
            break;
          }
        }
      }
    }
    entities.tanks.retain(|_, t| t.health > 0.0);
  }

  fn collide_bullet_shape(&self, entities: &mut Entities) {
    for cell in self.delta.grid.cells() {
      for a in 0..cell.len() {
        let entity = &cell[a];
        let bullet_id = match entity {
          Entity::Bullet(id) => id,
          _ => continue,
        };

        let bullet = match entities.bullets.get_mut(bullet_id) {
          Some(b) if b.can_collide() && b.health > 0.0 => b,
          _ => continue,
        };

        let dir = bullet.vel.normalized();
        let owner_id = bullet.owner_id;

        for entity in cell.iter() {
          let shape_id = match entity {
            Entity::Shape(id) => id,
            _ => continue,
          };

          let shape = match entities.shapes.get_mut(shape_id) {
            Some(s) => s,
            None => continue,
          };

          if !bullet.hits(shape.pos, shape.hitbox_radius()) {
            continue;
          }
          //

          let push_force = 50.0;
          let base = &mut shape.base;
          base.vel += dir * push_force * *base.mass;

          let destroyed = shape.take_damage(bullet.damage);
          if destroyed && let Some(tank) = entities.tanks.get_mut(&owner_id) {
            tank.xp(shape.xp);
          }

          bullet.hit(1.0);
          if bullet.health <= 0.0 {
            break;
          }
        }
      }
    }
    entities.bullets.retain(|_, b| b.health > 0.0);
    entities.shapes.retain(|_, s| s.health > 0.0);
  }

  fn colllide_tank_shape(&mut self, entities: &mut Entities) {
    for cell in self.delta.grid.cells() {
      for a in 0..cell.len() {
        let entity = &cell[a];
        let tank_id = match entity {
          Entity::Tank(id) => id,
          _ => continue,
        };

        let (t_pos, t_rad, t_imass, body_damage, can_body_damage) = {
          let t = match entities.tanks.get(tank_id) {
            Some(t) => t,
            None => continue,
          };
          (t.pos, t.bbox.radius, *t.mass, t.damage, t.can_damage())
        };

        for entity in cell.iter() {
          let shape_id = match entity {
            Entity::Shape(id) => id,
            _ => continue,
          };

          let shape = match entities.shapes.get_mut(shape_id) {
            Some(s) => s,
            None => continue,
          };

          let delta = t_pos - shape.pos;
          let dist2 = delta.length_squared();
          let min_dist = t_rad + shape.hitbox_radius();

          if dist2 == 0.0 || dist2 >= min_dist * min_dist {
            continue;
          }

          let dist = dist2.sqrt();
          let normal = delta / dist;
          let overlap = min_dist - dist;

          let s_imass = *shape.mass;

          if t_imass == 0.0 && s_imass == 0.0 {
            continue;
          }

          let inv_sum = t_imass + s_imass;
          let push_force = 200.0;

          if let Some(tank) = entities.tanks.get_mut(tank_id) {
            tank.vel += normal * push_force * (t_imass / inv_sum);
            tank.pos += normal * overlap * (t_imass / inv_sum) * 0.5;
          }

          shape.vel -= normal * push_force * (s_imass / inv_sum);
          shape.pos -= normal * overlap * (s_imass / inv_sum) * 0.5;

          if can_body_damage {
            if let Some(tank) = entities.tanks.get_mut(tank_id) {
              tank.apply_damage_cooldown();

              let was_killed = tank.take_damage(shape.damage);
              if was_killed {
                self.delta.deaths.insert(*tank_id, Entity::Shape(*shape_id));
              }
            }

            if shape.take_damage(body_damage)
              && let Some(tank) = entities.tanks.get_mut(tank_id)
            {
              tank.xp(shape.xp);
            }
          }
        }
      }
    }
    entities.shapes.retain(|_, s| s.health > 0.0);
  }

  fn collide_tank_tank(&mut self, entities: &mut Entities) {
    self.seen_pairs.clear();
    let grid = &self.delta.grid;
    let seen = &mut self.seen_pairs;

    for cell in grid.cells() {
      for a in 0..cell.len() {
        let entity = &cell[a];
        let id1 = match entity {
          Entity::Tank(id) => id,
          _ => continue,
        };

        for entity in cell.iter().skip(a + 1) {
          let id2 = match entity {
            Entity::Tank(id) => id,
            _ => continue,
          };

          let id1 = *id1;
          let id2 = *id2;
          let (small, large) = if id1 < id2 { (id1, id2) } else { (id2, id1) };
          if !seen.insert((small, large)) {
            continue;
          }

          let (damage1, damage2, tank1_can_damage, tank2_can_damage, normal, overlap) = {
            let t1 = match entities.tanks.get(&id1) {
              Some(t) => t,
              None => continue,
            };
            let t2 = match entities.tanks.get(&id2) {
              Some(t) => t,
              None => continue,
            };

            let delta = t1.pos - t2.pos;
            let dist_sq = delta.length_squared();
            let min_dist = t1.bbox.radius + t2.bbox.radius;

            if dist_sq == 0.0 || dist_sq >= min_dist * min_dist {
              continue;
            }

            let dist = dist_sq.sqrt();
            let normal = delta / dist;
            let overlap = (min_dist - dist) * 0.5;

            (t1.damage, t2.damage, t1.can_damage(), t2.can_damage(), normal, overlap)
          };

          let mut tank1_died = false;
          let mut tank2_died = false;

          if let Some(t1) = entities.tanks.get_mut(&id1) {
            t1.pos += normal * overlap;

            if tank2_can_damage {
              tank1_died = t1.take_damage(damage2);
            }

            if tank1_can_damage {
              t1.apply_damage_cooldown();
            }
          }

          if let Some(t2) = entities.tanks.get_mut(&id2) {
            t2.pos -= normal * overlap;

            if tank1_can_damage {
              tank2_died = t2.take_damage(damage1);
            }

            if tank2_can_damage {
              t2.apply_damage_cooldown();
            }
          }

          if tank1_died {
            self.delta.deaths.insert(id1, Entity::Tank(id2));
          }

          if tank2_died {
            self.delta.deaths.insert(id2, Entity::Tank(id1));
          }
        }
      }
    }
  }
}
