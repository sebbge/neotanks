use super::{Bullet, Shape, Tank};
use crate::game::{Vec2, models::bullet::BulletContext};
use rand::Rng;
use std::collections::HashMap;

// shape density
const SHAPES_PER_AREA: f32 = 20.0; // per 1000x1000 u
const SHAPE_SPAWN_RATE_PER_AREA: f32 = 0.5; // spawn rate per 1000x1000 u/s

pub enum GameEvent {
  TankKilled {
    killer_id: Option<u32>,
    victim_id: u32,
    victim_level: u32,
    victim_xp: u32,
    victim_kills: u32,
  },
}

pub struct World {
  pub tanks: HashMap<u32, Tank>,
  pub bullets: HashMap<u32, Bullet>,
  pub shapes: HashMap<u32, Shape>,
  pub size: f32,
  shape_spawn_timer: f32,
}

impl World {
  pub fn new() -> Self {
    let mut world = Self {
      tanks: HashMap::new(),
      bullets: HashMap::new(),
      shapes: HashMap::new(),
      size: 2000.0,
      shape_spawn_timer: 0.0,
    };

    let initial_shapes = world.max_shapes() / 2;
    for _ in 0..initial_shapes {
      world.spawn_shape();
    }

    world
  }

  fn max_shapes(&self) -> usize {
    let area = self.size * self.size;
    let reference_area = 1000.0 * 1000.0;
    ((area / reference_area) * SHAPES_PER_AREA) as usize
  }

  fn shape_spawn_rate(&self) -> f32 {
    let area = self.size * self.size;
    let reference_area = 1000.0 * 1000.0;
    (area / reference_area) * SHAPE_SPAWN_RATE_PER_AREA
  }

  pub fn add_tank(&mut self, id: u32, name: String) {
    let mut tank = Tank::new_basic(id, name, Vec2::ZERO);
    let tank_pos = self.find_safe_spawn_position(tank.data.radius, 100.0);
    tank.data.pos = tank_pos;
    self.tanks.insert(id, tank);
  }

  pub fn remove_tank(&mut self, id: u32) {
    self.tanks.remove(&id);
    self.bullets.retain(|_, b| b.data.owner_id != id);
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

  fn find_safe_spawn_position(&self, entity_radius: f32, margin: f32) -> Vec2 {
    let mut rng = rand::thread_rng();
    let clearance = entity_radius * 2.5;

    for _ in 0..50 {
      let x = rng.gen_range(margin..(self.size - margin));
      let y = rng.gen_range(margin..(self.size - margin));

      let mut is_safe = true;

      // check against tanks
      for tank in self.tanks.values() {
        let dx = x - tank.data.pos.x;
        let dy = y - tank.data.pos.y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < entity_radius + tank.data.radius + clearance {
          is_safe = false;
          break;
        }
      }

      // check against shapes
      if is_safe {
        for shape in self.shapes.values() {
          let dx = x - shape.pos.x;
          let dy = y - shape.pos.y;
          let dist = (dx * dx + dy * dy).sqrt();
          if dist < entity_radius + shape.radius + clearance {
            is_safe = false;
            break;
          }
        }
      }

      if is_safe {
        return Vec2::new(x, y);
      }
    }

    // fb to random pos
    let x = rng.gen_range(margin..(self.size - margin));
    let y = rng.gen_range(margin..(self.size - margin));
    Vec2::new(x, y)
  }

  fn spawn_shape(&mut self) {
    if self.shapes.len() >= self.max_shapes() {
      return;
    }

    let rng: f32 = rand::thread_rng().r#gen();
    let mut shape = if rng < 0.6 {
      Shape::new_square(Vec2::ZERO)
    } else if rng < 0.95 {
      Shape::new_triangle(Vec2::ZERO)
    } else {
      Shape::new_pentagon(Vec2::ZERO)
    };

    shape.pos = self.find_safe_spawn_position(shape.radius, 100.0);

    self.shapes.insert(shape.id, shape);
  }

  pub fn update(&mut self, dt: f32) -> Vec<GameEvent> {
    let mut events = Vec::new();

    for tank in self.tanks.values_mut() {
      tank.update(dt, self.size);
    }

    for shape in self.shapes.values_mut() {
      shape.update(dt, self.size);
    }

    // collisions

    // shape-shape
    let shape_ids: Vec<u32> = self.shapes.keys().cloned().collect();
    for i in 0..shape_ids.len() {
      for j in (i + 1)..shape_ids.len() {
        let id1 = shape_ids[i];
        let id2 = shape_ids[j];

        let (x1, y1, r1, m1) = {
          let s = self.shapes.get(&id1).unwrap();
          (s.pos.x, s.pos.y, s.hitbox_radius(), s.mass())
        };
        let (x2, y2, r2, m2) = {
          let s = self.shapes.get(&id2).unwrap();
          (s.pos.x, s.pos.y, s.hitbox_radius(), s.mass())
        };

        let dx = x2 - x1;
        let dy = y2 - y1;
        let dist = (dx * dx + dy * dy).sqrt();
        let min_dist = r1 + r2;

        if dist < min_dist && dist > 0.0 {
          // TODO: normalize() in a Vec2 type
          let nx = dx / dist;
          let ny = dy / dist;

          let overlap = min_dist - dist;
          let total_mass = m1 + m2;
          let sep1 = overlap * (m2 / total_mass);
          let sep2 = overlap * (m1 / total_mass);

          let push_force = 100.0;

          if let Some(s1) = self.shapes.get_mut(&id1) {
            s1.pos.x -= nx * sep1 * 0.5;
            s1.pos.y -= ny * sep1 * 0.5;
            s1.vel.x -= nx * push_force / m1;
            s1.vel.y -= ny * push_force / m1;
          }
          if let Some(s2) = self.shapes.get_mut(&id2) {
            s2.pos.x += nx * sep2 * 0.5;
            s2.pos.y += ny * sep2 * 0.5;
            s2.vel.x += nx * push_force / m2;
            s2.vel.y += ny * push_force / m2;
          }
        }
      }
    }

    // bullets
    let mut dead_bullets = Vec::new();
    for (id, bullet) in self.bullets.iter_mut() {
      let ctx = BulletContext {
        cursor: Vec2::ZERO, //todo
        world_size: self.size,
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
        && tank.take_damage(damage, true)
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

    //- Note: dead tanks are removed by game.rs

    // bullet-shape
    let mut shape_hits: Vec<(u32, u32, f32, f32, f32)> = Vec::new(); // (bullet_id, shape_id, damage, vel_x, vel_y)
    for bullet in self.bullets.values() {
      if !bullet.data.can_collide() {
        continue;
      }
      for shape in self.shapes.values() {
        if bullet.data.hits(shape.pos, shape.hitbox_radius()) {
          let dir = bullet.data.vel.normalized();
          shape_hits.push((bullet.data.id, shape.id, bullet.data.damage, dir.x, dir.y));
        }
      }
    }

    for (bullet_id, shape_id, damage, dir_x, dir_y) in shape_hits {
      let owner_id = self.bullets.get(&bullet_id).map(|b| b.data.owner_id);

      // push
      if let Some(shape) = self.shapes.get_mut(&shape_id) {
        let push_force = 50.0;
        let mass_factor = 1.0 / shape.mass();
        shape.vel.x += dir_x * push_force * mass_factor;
        shape.vel.y += dir_y * push_force * mass_factor;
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
        .map(|t| (t.data.pos.x, t.data.pos.y, t.data.radius, t.get_body_damage(), t.can_body_damage()));

      if let Some((tx, ty, tr, body_damage, can_body_damage)) = tank_data {
        let mut hit_shapes: Vec<(u32, f32, f32, f32, f32, f32, f32)> = Vec::new(); // (shape_id, shape_damage, tank_body_damage, nx, ny, overlap, shape_mass)

        for (shape_id, shape) in self.shapes.iter() {
          let dx = tx - shape.pos.x;
          let dy = ty - shape.pos.y;
          let dist = (dx * dx + dy * dy).sqrt();
          let min_dist = tr + shape.hitbox_radius();

          if dist < min_dist && dist > 0.0 {
            let nx = dx / dist;
            let ny = dy / dist;
            let overlap = min_dist - dist;
            hit_shapes.push((*shape_id, shape.damage, body_damage, nx, ny, overlap, shape.mass()));
          }
        }

        for (shape_id, shape_damage, tank_body_damage, nx, ny, overlap, shape_mass) in hit_shapes {
          // push both apart
          let push_force = 200.0;
          let tank_mass = 2.0;
          let total_mass = tank_mass + shape_mass;

          // push tank away from shape
          if let Some(tank) = self.tanks.get_mut(&tank_id) {
            let tank_push_ratio = shape_mass / total_mass;
            tank.data.vel.x += nx * push_force * tank_push_ratio;
            tank.data.vel.y += ny * push_force * tank_push_ratio;
            // prevent overlap
            tank.data.pos.x += nx * overlap * 0.5;
            tank.data.pos.y += ny * overlap * 0.5;
          }

          // push shape away from tank
          if let Some(shape) = self.shapes.get_mut(&shape_id) {
            let shape_push_ratio = tank_mass / total_mass;
            shape.vel.x -= nx * push_force * shape_push_ratio;
            shape.vel.y -= ny * push_force * shape_push_ratio;
            // prevent overlap
            shape.pos.x -= nx * overlap * 0.5;
            shape.pos.y -= ny * overlap * 0.5;
          }

          if !can_body_damage {
            continue;
          }

          if let Some(tank) = self.tanks.get_mut(&tank_id) {
            tank.apply_body_damage_cooldown();
          }

          if let Some(tank) = self.tanks.get_mut(&tank_id)
            && tank.take_damage(shape_damage * 0.5, false)
          {
            events.push(GameEvent::TankKilled {
              killer_id: None,
              victim_id: tank_id,
              victim_level: tank.data.level,
              victim_xp: tank.data.xp,
              victim_kills: tank.data.kills,
            });
          }

          if let Some(shape) = self.shapes.get_mut(&shape_id)
            && shape.take_damage(tank_body_damage)
          {
            // shape destroyed
            let xp = shape.xp_value;
            if let Some(tank) = self.tanks.get_mut(&tank_id) {
              tank.data.add_xp(xp);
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
            let dx = tank1.data.pos.x - tank2.data.pos.x;
            let dy = tank1.data.pos.y - tank2.data.pos.y;
            let dist = (dx * dx + dy * dy).sqrt();
            let min_dist = tank1.data.radius + tank2.data.radius;

            if dist < min_dist && dist > 0.0 {
              Some((tank1.get_body_damage(), tank2.get_body_damage(), dx / dist, dy / dist, (min_dist - dist) / 2.0))
            } else {
              None
            }
          } else {
            None
          }
        };

        if let Some((damage1, damage2, nx, ny, overlap)) = collision {
          let tank1_can_damage = self.tanks.get(&id1).map(|t| t.can_body_damage()).unwrap_or(false);
          let tank2_can_damage = self.tanks.get(&id2).map(|t| t.can_body_damage()).unwrap_or(false);

          let mut tank1_died = false;
          let mut tank2_died = false;
          let mut tank1_stats = (0u32, 0u32, 0u32);
          let mut tank2_stats = (0u32, 0u32, 0u32);

          if let Some(tank1) = self.tanks.get_mut(&id1) {
            tank1.data.pos.x += nx * overlap;
            tank1.data.pos.y += ny * overlap;
            if tank2_can_damage {
              tank1_died = tank1.take_damage(damage2 * 0.1, true);
            }
            tank1_stats = (tank1.data.level, tank1.data.xp, tank1.data.kills);
            if tank1_can_damage {
              tank1.apply_body_damage_cooldown();
            }
          }
          if let Some(tank2) = self.tanks.get_mut(&id2) {
            tank2.data.pos.x -= nx * overlap;
            tank2.data.pos.y -= ny * overlap;
            if tank1_can_damage {
              tank2_died = tank2.take_damage(damage1 * 0.1, true);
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
