use crate::{
  entity::{
    bullet::{Bullet, BulletContext},
    shape::Shape,
    tank::Tank,
  },
  types::{Id, Rect, Vec2, Xp},
};

use std::collections::{HashMap, HashSet};

mod grid;
pub use grid::Entity;
use grid::SpatialGrid;

// shape density
const SHAPES_PER_AREA: f32 = 20.0; // per 1000x1000 u
const SHAPE_SPAWN_RATE_PER_AREA: f32 = 0.5; // spawn rate per 1000x1000 u/s

#[allow(dead_code)]
pub enum WorldEvent {
  TankKilled {
    killer_id: u32,
    killer_name: String,
    victim_id: u32,
    victim_name: String,
    victim_level: u8,
    victim_xp: Xp,
    victim_kills: u32,
  },
  PlayerJoined {
    id: u32,
    name: String,
    x: f32,
    y: f32,
  },
  PlayerLeft {
    id: u32,
    name: String,
  },
}

pub struct WorldState<'a> {
  pub tanks: &'a HashMap<Id, Tank>,
  pub bullets: &'a HashMap<Id, Bullet>,
  pub shapes: &'a HashMap<Id, Shape>,
  pub deaths: &'a HashMap<Id, Entity>,
  pub grid: &'a SpatialGrid,
}

pub struct World {
  pub tanks: HashMap<Id, Tank>,
  pub bullets: HashMap<Id, Bullet>,
  pub shapes: HashMap<Id, Shape>,
  pub deaths: HashMap<Id, Entity>,
  pub bounds: Rect,
  pub grid: SpatialGrid,
  pub shape_spawn_timer: f32,
}

impl World {
  pub fn new(bounds: Rect) -> Self {
    Self {
      tanks: HashMap::new(),
      bullets: HashMap::new(),
      shapes: HashMap::new(),
      deaths: HashMap::new(),
      bounds,
      grid: SpatialGrid::new(128.0),
      shape_spawn_timer: 0.0,
    }
  }

  pub fn get_world_state(&self) -> WorldState<'_> {
    WorldState {
      tanks: &self.tanks,
      bullets: &self.bullets,
      shapes: &self.shapes,
      deaths: &self.deaths,
      grid: &self.grid,
    }
  }

  pub fn max_shapes(&self) -> usize {
    ((self.bounds.area() / 1_000_000.0) * SHAPES_PER_AREA) as usize
  }

  pub fn shape_spawn_rate(&self) -> f32 {
    1.0 / ((self.bounds.area() / 1_000_000.0) * SHAPE_SPAWN_RATE_PER_AREA)
  }

  pub fn add_tank(&mut self, mut tank: Tank) -> (String, Vec2) {
    tank.pos = self.find_safe_spawn_position(tank.bbox.radius);

    let name = tank.name.clone();
    let pos = tank.pos;
    self.deaths.remove(&tank.id);
    self.tanks.insert(tank.id, tank);
    (name, pos)
  }

  pub fn remove_tank(&mut self, id: u32) -> Option<Tank> {
    self.bullets.retain(|_, b| b.owner_id != id);
    self.tanks.remove(&id)
  }

  fn find_safe_spawn_position(&self, entity_radius: f32) -> Vec2 {
    let mut rng = rand::rng();
    let clearance = entity_radius * 2.5;

    for _ in 0..50 {
      let point = self.bounds.random_point(&mut rng, clearance);

      let mut is_safe = true;

      for tank in self.tanks.values() {
        let min_dist = entity_radius + tank.bbox.radius + clearance;
        let min_dist2 = min_dist * min_dist;

        if point.distance_squared(tank.pos) < min_dist2 {
          is_safe = false;
          break;
        }
      }

      if is_safe {
        for shape in self.shapes.values() {
          let min_dist = entity_radius + shape.bbox.radius + clearance;
          let min_dist2 = min_dist * min_dist;

          if point.distance_squared(shape.pos) < min_dist2 {
            is_safe = false;
            break;
          }
        }
      }

      if is_safe {
        return point;
      }
    }

    self.bounds.random_point(&mut rng, clearance) //fb
  }

  pub fn spawn_shape(&mut self, mut shape: Shape) {
    if self.shapes.len() >= self.max_shapes() {
      return;
    }

    shape.pos = self.find_safe_spawn_position(shape.bbox.radius);
    self.shapes.insert(shape.id, shape);
  }

  pub fn update(&mut self, dt: f32) -> Vec<WorldEvent> {
    self.grid.clear();

    // update entities & grid
    for tank in self.tanks.values_mut() {
      tank.update(dt, &self.bounds);
      self.grid.add_tank(tank.id, tank.pos, tank.bbox.radius);
      for bullet in tank.shoot() {
        self.bullets.insert(bullet.id, bullet);
      }
    }

    for bullet in self.bullets.values_mut() {
      self.grid.add_bullet(bullet.id, bullet.pos, bullet.bbox.radius);
    }

    for shape in self.shapes.values_mut() {
      shape.update(dt, self.bounds);
      self.grid.add_shape(shape.id, shape.pos, shape.bbox.radius);
    }

    self.bullets.retain(|_, bullet| {
      let ctx = BulletContext {
        cursor: Vec2::ZERO, // TODO
        world_bounds: self.bounds,
      };

      bullet.update(dt, &ctx)
    });

    // collisions

    // shape - shape
    let mut seen = HashSet::new();
    for cell in self.grid.cells() {
      for a in 0..cell.len() {
        let entity = cell[a];
        let id1 = match entity {
          Entity::Shape { id } => id,
          _ => continue,
        };

        for entity in cell.iter().skip(a + 1) {
          let id2 = match entity {
            Entity::Shape { id } => id,
            _ => continue,
          };

          let (small, large) = if id1 < *id2 { (id1, *id2) } else { (*id2, id1) };
          if !seen.insert((small, large)) {
            continue;
          }
          //

          let (p1, r1, m1, v1) = {
            let s = &self.shapes[&id1];
            (s.pos, s.hitbox_radius(), *s.mass, s.vel)
          };
          let (p2, r2, m2, v2) = {
            let s = &self.shapes[id2];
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

            if let Some(s1) = self.shapes.get_mut(&id1) {
              s1.pos -= correction * m1;
            }
            if let Some(s2) = self.shapes.get_mut(id2) {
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

          if let Some(s1) = self.shapes.get_mut(&id1) {
            s1.vel -= impulse * m1;
          }
          if let Some(s2) = self.shapes.get_mut(id2) {
            s2.vel += impulse * m2;
          }
        }
      }
    }

    // bullet - tank
    let mut events = Vec::new();
    for cell in self.grid.cells() {
      for a in 0..cell.len() {
        let entity = cell[a];
        let bullet_id = match entity {
          Entity::Bullet { id } => id,
          _ => continue,
        };

        let bullet = match self.bullets.get_mut(&bullet_id) {
          Some(b) if b.can_collide() => b,
          _ => continue,
        };

        for entity in cell.iter() {
          let tank_id = match entity {
            Entity::Tank { id } => id,
            _ => continue,
          };

          if bullet.owner_id == *tank_id {
            continue;
          }

          let (hit, tank_level, tank_xp, tank_kills, tank_name) = {
            let tank = match self.tanks.get(tank_id) {
              Some(t) => t,
              None => continue,
            };

            if !bullet.hits(tank.pos, tank.bbox.radius) {
              continue;
            }

            (true, tank.level, tank.xp, tank.kills, tank.name.clone())
          };

          if !hit {
            continue;
          }

          //
          bullet.apply_damage(1.0);

          let tank_died = if let Some(tank) = self.tanks.get_mut(tank_id) {
            tank.take_damage(bullet.damage)
          } else {
            false
          };

          if tank_died {
            let xp_reward = 50 + (tank_level as u32 * 10);

            if let Some(killer) = self.tanks.get_mut(&bullet.owner_id) {
              killer.add_xp(xp_reward);

              self.deaths.insert(*tank_id, Entity::Tank { id: killer.id });
              events.push(WorldEvent::TankKilled {
                killer_id: killer.id,
                killer_name: killer.name.clone(),
                victim_id: *tank_id,
                victim_name: tank_name,
                victim_level: tank_level,
                victim_xp: tank_xp,
                victim_kills: tank_kills,
              });
            }
          }

          if bullet.health <= 0.0 {
            break;
          }
        }
      }
    }
    self.bullets.retain(|_, b| b.health > 0.0);
    self.tanks.retain(|_, t| t.health > 0.0);

    // bullet - shape
    for cell in self.grid.cells() {
      for a in 0..cell.len() {
        let entity = cell[a];
        let bullet_id = match entity {
          Entity::Bullet { id } => id,
          _ => continue,
        };

        let bullet = match self.bullets.get_mut(&bullet_id) {
          Some(b) if b.can_collide() => b,
          _ => continue,
        };

        let dir = bullet.vel.normalized();
        let owner_id = bullet.owner_id;

        for entity in cell.iter() {
          let shape_id = match entity {
            Entity::Shape { id } => id,
            _ => continue,
          };

          let shape = match self.shapes.get_mut(shape_id) {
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
          if destroyed && let Some(tank) = self.tanks.get_mut(&owner_id) {
            tank.add_xp(shape.xp);
          }

          bullet.apply_damage(1.0);
          if bullet.health <= 0.0 {
            break;
          }
        }
      }
    }
    self.bullets.retain(|_, b| b.health > 0.0);
    self.shapes.retain(|_, s| s.health > 0.0);

    // tank - shapes
    for cell in self.grid.cells() {
      for a in 0..cell.len() {
        let entity = cell[a];
        let tank_id = match entity {
          Entity::Tank { id } => id,
          _ => continue,
        };

        let (t_pos, t_rad, t_imass, body_damage, can_body_damage) = {
          let t = match self.tanks.get(&tank_id) {
            Some(t) => t,
            None => continue,
          };
          (t.pos, t.bbox.radius, *t.mass, t.get_body_damage(), t.can_body_damage())
        };

        for entity in cell.iter() {
          let shape_id = match entity {
            Entity::Shape { id } => id,
            _ => continue,
          };

          let shape = match self.shapes.get_mut(shape_id) {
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

          if let Some(tank) = self.tanks.get_mut(&tank_id) {
            tank.vel += normal * push_force * (t_imass / inv_sum);
            tank.pos += normal * overlap * (t_imass / inv_sum) * 0.5;
          }

          shape.vel -= normal * push_force * (s_imass / inv_sum);
          shape.pos -= normal * overlap * (s_imass / inv_sum) * 0.5;

          if can_body_damage {
            if let Some(tank) = self.tanks.get_mut(&tank_id) {
              tank.apply_body_damage_cooldown();

              let was_killed = tank.take_damage(shape.damage);
              if was_killed {
                self.deaths.insert(tank_id, Entity::Shape { id: *shape_id });
                events.push(WorldEvent::TankKilled {
                  killer_id: shape.id,
                  killer_name: shape.name.clone(),
                  victim_id: tank_id,
                  victim_name: tank.name.clone(),
                  victim_level: tank.level,
                  victim_xp: tank.xp,
                  victim_kills: tank.kills,
                });
              }
            }

            if shape.take_damage(body_damage)
              && let Some(tank) = self.tanks.get_mut(&tank_id)
            {
              tank.add_xp(shape.xp);
            }
          }
        }
      }
    }
    self.shapes.retain(|_, s| s.health > 0.0);

    // tank - tank (body)
    let tank_ids: Vec<u32> = self.tanks.keys().cloned().collect();
    for a in 0..tank_ids.len() {
      let id1 = tank_ids[a];
      for id2 in tank_ids.iter().skip(a + 1) {
        let (n1, n2, damage1, damage2, normal, overlap) = {
          let t1 = match self.tanks.get(&id1) {
            Some(t) => t,
            None => continue,
          };
          let t2 = match self.tanks.get(id2) {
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

          (t1.name.clone(), t2.name.clone(), t1.get_body_damage(), t2.get_body_damage(), normal, overlap)
        };

        let tank1_can_damage = self.tanks.get(&id1).map(|t| t.can_body_damage()).unwrap_or(false);
        let tank2_can_damage = self.tanks.get(id2).map(|t| t.can_body_damage()).unwrap_or(false);

        let mut tank1_died = false;
        let mut tank2_died = false;
        let mut tank1_stats = (0, 0, 0);
        let mut tank2_stats = (0, 0, 0);

        if let Some(t1) = self.tanks.get_mut(&id1) {
          t1.pos += normal * overlap;

          if tank2_can_damage {
            tank1_died = t1.take_damage(damage2);
          }

          tank1_stats = (t1.level, t1.xp, t1.kills);

          if tank1_can_damage {
            t1.apply_body_damage_cooldown();
          }
        }

        if let Some(t2) = self.tanks.get_mut(id2) {
          t2.pos -= normal * overlap;

          if tank1_can_damage {
            tank2_died = t2.take_damage(damage1);
          }

          tank2_stats = (t2.level, t2.xp, t2.kills);

          if tank2_can_damage {
            t2.apply_body_damage_cooldown();
          }
        }

        if tank1_died {
          self.deaths.insert(id1, Entity::Tank { id: *id2 });
          events.push(WorldEvent::TankKilled {
            killer_id: *id2,
            killer_name: n2.clone(),
            victim_id: id1,
            victim_name: n1.clone(),
            victim_level: tank1_stats.0,
            victim_xp: tank1_stats.1,
            victim_kills: tank1_stats.2,
          });
        }

        if tank2_died {
          self.deaths.insert(*id2, Entity::Tank { id: id1 });
          events.push(WorldEvent::TankKilled {
            killer_id: id1,
            killer_name: n1.clone(),
            victim_id: *id2,
            victim_name: n2.clone(),
            victim_level: tank2_stats.0,
            victim_xp: tank2_stats.1,
            victim_kills: tank2_stats.2,
          });
        }
      }
    }

    events
  }
}
