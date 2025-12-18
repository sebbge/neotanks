use crate::{Rect, Vec2};
use rand::Rng;
use std::collections::HashMap;

mod shape;
pub use shape::Shape;

mod tank;
pub use tank::Tank;

mod cannon;

mod bullet;
pub use bullet::Bullet;

// shape density
const SHAPES_PER_AREA: f32 = 20.0; // per 1000x1000 u
const SHAPE_SPAWN_RATE_PER_AREA: f32 = 0.5; // spawn rate per 1000x1000 u/s

const STAT_MULTIPLIER: f32 = 0.1;
fn stat_scale(base: f32, stat: u8, salt: f32) -> f32 {
  base * (1.0 + stat as f32 * STAT_MULTIPLIER * salt)
}

pub enum GameEvent {
  TankKilled {
    killer_id: Option<u32>,
    victim_id: u32,
    victim_level: u32,
    victim_xp: u32,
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

pub struct WorldState {
  pub tanks: Vec<Tank>,
  pub shapes: Vec<Shape>,
  pub bullets: Vec<Bullet>,
}

pub struct World {
  pub tanks: HashMap<u32, Tank>,
  pub bullets: HashMap<u32, Bullet>,
  pub shapes: HashMap<u32, Shape>,
  pub bounds: Rect,
  shape_spawn_timer: f32,
}

impl World {
  pub fn new(bounds: Rect) -> Self {
    let mut world = Self {
      tanks: HashMap::new(),
      bullets: HashMap::new(),
      shapes: HashMap::new(),
      bounds,
      shape_spawn_timer: 0.0,
    };

    let initial_shapes = world.max_shapes() / 2;
    for _ in 0..initial_shapes {
      world.spawn_shape();
    }

    world
  }

  pub fn get_world_state(&self) -> WorldState {
    WorldState {
      tanks: self.tanks.values().cloned().collect(),
      bullets: self.bullets.values().cloned().collect(),
      shapes: self.shapes.values().cloned().collect(),
    }
  }

  fn max_shapes(&self) -> usize {
    ((self.bounds.area() / 1000.0 * 1000.0) * SHAPES_PER_AREA) as usize
  }

  fn shape_spawn_rate(&self) -> f32 {
    (self.bounds.area() / 1000.0 * 1000.0) * SHAPE_SPAWN_RATE_PER_AREA
  }

  pub fn add_tank(&mut self, id: u32, name: String) -> Tank {
    let mut tank = Tank::new_arenacloser(id, name, Vec2::ZERO);
    let tank_pos = self.find_safe_spawn_position(tank.data.radius);
    tank.data.pos = tank_pos;
    self.tanks.insert(id, tank.clone());
    tank
  }

  pub fn remove_tank(&mut self, id: u32) -> Option<Tank> {
    self.bullets.retain(|_, b| b.data.owner_id != id);
    self.tanks.remove(&id)
  }

  pub fn tank_shoot(&mut self, tank_id: u32) -> Option<Vec<u32>> {
    let tank = self.tanks.get_mut(&tank_id)?;

    let bullets = tank.shoot();
    if bullets.is_empty() {
      return None;
    }

    let mut ids = Vec::with_capacity(bullets.len());

    for bullet in bullets {
      let id = bullet.data.id;
      self.bullets.insert(id, bullet);
      ids.push(id);
    }

    Some(ids)
  }

  fn find_safe_spawn_position(&self, entity_radius: f32) -> Vec2 {
    let mut rng = rand::rng();
    let clearance = entity_radius * 2.5;

    for _ in 0..50 {
      let point = self.bounds.random_point(&mut rng, clearance);

      let mut is_safe = true;

      for tank in self.tanks.values() {
        let min_dist = entity_radius + tank.data.radius + clearance;
        let min_dist2 = min_dist * min_dist;

        if point.distance_between_squared(tank.data.pos) < min_dist2 {
          is_safe = false;
          break;
        }
      }

      if is_safe {
        for shape in self.shapes.values() {
          let min_dist = entity_radius + shape.radius + clearance;
          let min_dist2 = min_dist * min_dist;

          if point.distance_between_squared(shape.pos) < min_dist2 {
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

  fn spawn_shape(&mut self) {
    if self.shapes.len() >= self.max_shapes() {
      return;
    }

    let rng: f32 = rand::rng().random();
    let mut shape = if rng < 0.6 {
      Shape::new_square(Vec2::ZERO)
    } else if rng < 0.94 {
      Shape::new_triangle(Vec2::ZERO)
    } else if rng < 0.99 {
      Shape::new_pentagon(Vec2::ZERO)
    } else {
      Shape::new_hexagon(Vec2::ZERO)
    };

    shape.pos = self.find_safe_spawn_position(shape.radius);

    self.shapes.insert(shape.id, shape);
  }

  pub fn update(&mut self, dt: f32) -> Vec<GameEvent> {
    let mut events = Vec::new();

    for tank in self.tanks.values_mut() {
      tank.update(dt, self.bounds);
    }

    for shape in self.shapes.values_mut() {
      shape.update(dt, self.bounds);
    }

    let shape_ids: Vec<u32> = self.shapes.keys().copied().collect();
    for a in 0..shape_ids.len() {
      for b in (a + 1)..shape_ids.len() {
        let id1 = shape_ids[a];
        let id2 = shape_ids[b];

        let (p1, r1, inv_m1) = {
          let s = &self.shapes[&id1];
          (s.pos, s.hitbox_radius(), *s.imass)
        };
        let (p2, r2, inv_m2) = {
          let s = &self.shapes[&id2];
          (s.pos, s.hitbox_radius(), *s.imass)
        };

        let delta = p2 - p1;
        let dist2 = delta.length_squared();

        // broad rejection
        let min_dist = r1 + r2;
        let min_dist2 = min_dist * min_dist;

        if dist2 >= min_dist2 || dist2 == 0.0 {
          continue;
        }

        let dist = dist2.sqrt();
        let normal = delta * (1.0 / dist);

        let overlap = min_dist - dist;
        let inv_mass_sum = inv_m1 + inv_m2;

        let sep1 = overlap * (inv_m1 / inv_mass_sum);
        let sep2 = overlap * (inv_m2 / inv_mass_sum);

        let push_force = 100.0;

        if let Some(s1) = self.shapes.get_mut(&id1) {
          s1.pos -= normal * (sep1 * 0.5);
          s1.vel -= normal * (push_force * inv_m1);
        }

        if let Some(s2) = self.shapes.get_mut(&id2) {
          s2.pos += normal * (sep2 * 0.5);
          s2.vel += normal * (push_force * inv_m2);
        }
      }
    }

    // bullets
    let mut dead_bullets = Vec::new();
    for (id, bullet) in self.bullets.iter_mut() {
      let ctx = bullet::BulletContext {
        cursor: Vec2::ZERO, //todo
        world_bounds: self.bounds,
      };
      if !bullet.update(dt, &ctx) {
        dead_bullets.push(*id);
      }
    }
    for id in dead_bullets {
      self.bullets.remove(&id);
    }

    // spawn shapes
    self.shape_spawn_timer += dt;
    let spawn_interval = 1.0 / self.shape_spawn_rate();
    while self.shape_spawn_timer >= spawn_interval {
      self.shape_spawn_timer -= spawn_interval;
      self.spawn_shape();
    }

    // bullet-tank
    let mut bullet_hits: Vec<(u32, u32, f32)> = Vec::new(); // (bullet_id, tank_id, damage)
    for bullet in self.bullets.values() {
      if !bullet.data.can_collide() {
        continue;
      }
      for tank in self.tanks.values() {
        if bullet.data.owner_id != tank.data.id && bullet.data.hits(tank.data.pos, tank.data.radius) {
          bullet_hits.push((bullet.data.id, tank.data.id, bullet.data.damage));
        }
      }
    }

    for (bullet_id, tank_id, damage) in bullet_hits {
      let owner_id = self.bullets.get(&bullet_id).map(|b| b.data.owner_id);

      if let Some(tank) = self.tanks.get_mut(&tank_id)
        && tank.take_damage(damage)
      {
        // tank killed
        events.push(GameEvent::TankKilled {
          killer_id: owner_id,
          victim_id: tank_id,
          victim_level: tank.data.level,
          victim_xp: tank.data.xp,
          victim_kills: tank.data.kills,
        });

        // xp to killer
        if let Some(killer_id) = owner_id {
          let xp_reward = 50 + tank.data.level * 10;
          if let Some(killer) = self.tanks.get_mut(&killer_id) {
            killer.data.add_xp(xp_reward);
          }
        }
      }

      // reduce bullet power
      if let Some(bullet) = self.bullets.get_mut(&bullet_id) {
        bullet.apply_damage(1.0);
        if bullet.data.penetration <= 0.0 {
          self.bullets.remove(&bullet_id);
        }
      }
    }

    let dead_tanks: Vec<u32> = self.tanks.iter().filter(|(_, t)| t.data.health <= 0.0).map(|(id, _)| *id).collect();
    for id in dead_tanks {
      self.tanks.remove(&id);
    }

    // bullet-shape
    let mut shape_hits: Vec<(u32, u32, f32, Vec2)> = Vec::new(); // (bullet_id, shape_id, damage, vel_x, vel_y)
    for bullet in self.bullets.values() {
      if !bullet.data.can_collide() {
        continue;
      }
      for shape in self.shapes.values() {
        if bullet.data.hits(shape.pos, shape.hitbox_radius()) {
          let dir = bullet.data.vel.normalized();
          shape_hits.push((bullet.data.id, shape.id, bullet.data.damage, dir));
        }
      }
    }

    for (bullet_id, shape_id, damage, dir) in shape_hits {
      let owner_id = self.bullets.get(&bullet_id).map(|b| b.data.owner_id);

      // push
      if let Some(shape) = self.shapes.get_mut(&shape_id) {
        let push_force = 50.0;
        shape.vel += dir * push_force * *shape.imass;
      }

      if let Some(shape) = self.shapes.get_mut(&shape_id)
        && shape.take_damage(damage)
      {
        // shape destroyed
        if let Some(tank_id) = owner_id {
          let xp = shape.xp_value;
          if let Some(tank) = self.tanks.get_mut(&tank_id) {
            tank.data.add_xp(xp);
          }
        }
      }

      // reduce bullet power
      if let Some(bullet) = self.bullets.get_mut(&bullet_id) {
        bullet.apply_damage(1.0);
        if bullet.data.penetration <= 0.0 {
          self.bullets.remove(&bullet_id);
        }
      }
    }

    // remove dead shapes
    let dead_shapes: Vec<u32> = self.shapes.iter().filter(|(_, s)| s.health <= 0.0).map(|(id, _)| *id).collect();
    for id in dead_shapes {
      self.shapes.remove(&id);
    }

    // tank-shape
    let tank_ids: Vec<u32> = self.tanks.keys().cloned().collect();
    for tank_id in tank_ids {
      let tank_data = self
        .tanks
        .get(&tank_id)
        .map(|t| (t.data.pos, t.data.radius, *t.data.imass, t.get_body_damage(), t.can_body_damage()));

      if let Some((t, tr, tm, body_damage, can_body_damage)) = tank_data {
        let mut hit_shapes: Vec<(u32, f32, f32, Vec2, f32, f32)> = Vec::new(); // (shape_id, shape_damage, tank_body_damage, n, overlap, shape_mass)

        // Broad + narrow phase detection
        for (shape_id, shape) in self.shapes.iter() {
          let d = t - shape.pos;
          let dist = d.length_squared().sqrt();
          let min_dist = tr + shape.hitbox_radius();

          if dist < min_dist && dist > 0.0 {
            let n = d / dist;
            let overlap = min_dist - dist;
            hit_shapes.push((*shape_id, shape.damage, body_damage, n, overlap, *shape.imass));
          }
        }

        for (shape_id, shape_damage, tank_body_damage, normal, overlap, shape_mass) in hit_shapes {
          if tm == 0.0 && shape_mass == 0.0 {
            continue; // static
          }

          let total_mass = tm + shape_mass;
          let push_force = 200.0;

          let tank_impulse = push_force * tm / total_mass;
          let shape_impulse = push_force * shape_mass / total_mass;

          // speed
          if let Some(tank_mut) = self.tanks.get_mut(&tank_id) {
            tank_mut.data.vel += normal * tank_impulse;
            tank_mut.data.pos += normal * overlap * (tm / total_mass) * 0.5;
          }
          if let Some(shape_mut) = self.shapes.get_mut(&shape_id) {
            shape_mut.vel -= normal * shape_impulse;
            shape_mut.pos -= normal * overlap * (shape_mass / total_mass) * 0.5;
          }

          if !can_body_damage {
            continue;
          }

          if let Some(tank_mut) = self.tanks.get_mut(&tank_id) {
            tank_mut.apply_body_damage_cooldown();
          }

          if let Some(tank_mut) = self.tanks.get_mut(&tank_id)
            && tank_mut.take_damage(shape_damage)
          {
            events.push(GameEvent::TankKilled {
              killer_id: None,
              victim_id: tank_id,
              victim_level: tank_mut.data.level,
              victim_xp: tank_mut.data.xp,
              victim_kills: tank_mut.data.kills,
            });
          }

          if let Some(shape_mut) = self.shapes.get_mut(&shape_id)
            && shape_mut.take_damage(tank_body_damage)
          {
            println!("damaged: {}", can_body_damage);
            let xp = shape_mut.xp_value;
            if let Some(tank_mut) = self.tanks.get_mut(&tank_id) {
              tank_mut.data.add_xp(xp);
            }
          }
        }
      }
    }

    // remove dead shapes
    let dead_shapes: Vec<u32> = self.shapes.iter().filter(|(_, s)| s.health <= 0.0).map(|(id, _)| *id).collect();
    for id in dead_shapes {
      self.shapes.remove(&id);
    }

    // tank-tank
    let tank_ids: Vec<u32> = self.tanks.keys().cloned().collect();
    for i in 0..tank_ids.len() {
      for j in (i + 1)..tank_ids.len() {
        let id1 = tank_ids[i];
        let id2 = tank_ids[j];

        let collision = {
          let t1 = self.tanks.get(&id1);
          let t2 = self.tanks.get(&id2);

          if let (Some(tank1), Some(tank2)) = (t1, t2) {
            let delta = tank1.data.pos - tank2.data.pos;
            let dist = delta.length_squared().sqrt();
            let min_dist = tank1.data.radius + tank2.data.radius;

            if dist < min_dist && dist > 0.0 {
              Some((tank1.get_body_damage(), tank2.get_body_damage(), delta / dist, (min_dist - dist) / 2.0))
            } else {
              None
            }
          } else {
            None
          }
        };

        if let Some((damage1, damage2, normal, overlap)) = collision {
          let tank1_can_damage = self.tanks.get(&id1).map(|t| t.can_body_damage()).unwrap_or(false);
          let tank2_can_damage = self.tanks.get(&id2).map(|t| t.can_body_damage()).unwrap_or(false);

          let mut tank1_died = false;
          let mut tank2_died = false;
          let mut tank1_stats = (0u32, 0u32, 0u32);
          let mut tank2_stats = (0u32, 0u32, 0u32);

          if let Some(tank1) = self.tanks.get_mut(&id1) {
            tank1.data.pos += normal * overlap;
            if tank2_can_damage {
              tank1_died = tank1.take_damage(damage2);
            }
            tank1_stats = (tank1.data.level, tank1.data.xp, tank1.data.kills);
            if tank1_can_damage {
              tank1.apply_body_damage_cooldown();
            }
          }
          if let Some(tank2) = self.tanks.get_mut(&id2) {
            tank2.data.pos -= normal * overlap;
            if tank1_can_damage {
              tank2_died = tank2.take_damage(damage1);
            }
            tank2_stats = (tank2.data.level, tank2.data.xp, tank2.data.kills);
            if tank2_can_damage {
              tank2.apply_body_damage_cooldown();
            }
          }

          if tank1_died {
            events.push(GameEvent::TankKilled {
              killer_id: Some(id2),
              victim_id: id1,
              victim_level: tank1_stats.0,
              victim_xp: tank1_stats.1,
              victim_kills: tank1_stats.2,
            });
          }
          if tank2_died {
            events.push(GameEvent::TankKilled {
              killer_id: Some(id1),
              victim_id: id2,
              victim_level: tank2_stats.0,
              victim_xp: tank2_stats.1,
              victim_kills: tank2_stats.2,
            });
          }
        }
      }
    }

    events
  }
}
