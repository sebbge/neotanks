use engine::meta::tank_module::*;
// =========================== //
// ! bot AI prototype by Gemini

use rand::Rng;

pub struct BotAI {
  state_timer: f32,
  strafe_dir: f32,
  aim_offset: f32,
  wander_target: Vec2,
  pause_timer: f32,
  last_target_id: Option<u32>,
}

impl Default for BotAI {
  fn default() -> Self {
    Self {
      state_timer: 0.0,
      strafe_dir: 1.0,
      aim_offset: 0.0,
      wander_target: Vec2::ZERO,
      pause_timer: 0.0,
      last_target_id: None,
    }
  }
}

impl TankModule for BotAI {
  fn on_update(&mut self, tank: &mut TankData, σ: &Step, world: &Cached) -> ModuleAction {
    let pos = tank.base.pos;
    let mut rng = rand::rng();

    self.state_timer -= σ.dt;
    self.pause_timer -= σ.dt;

    if self.state_timer <= 0.0 {
      self.state_timer = rng.random_range(0.8..2.5);
      self.strafe_dir = if rng.random_bool(0.5) { 1.0 } else { -1.0 };
      self.aim_offset = rng.random_range(-0.10..0.10);
      self.wander_target = pos + Vec2::new(rng.random_range(-500.0..500.0), rng.random_range(-500.0..500.0));
    }

    let mut my_bullet_damage = 5.0;
    for bullet in world.bullets.values() {
      if bullet.owner_id == tank.base.id {
        my_bullet_damage = bullet.damage;
        break;
      }
    }
    let dps = (my_bullet_damage * 1.8).max(1.0);

    let nearest_tank = world.tanks.iter().filter(|(id, _)| **id != tank.base.id).min_by(|(_, a), (_, b)| {
      let da = pos.distance_squared(Vec2::new(a.x, a.y));
      let db = pos.distance_squared(Vec2::new(b.x, b.y));
      let score_a = da * (1.0 + (a.level as f32 / tank.level.max(1) as f32)) * (a.health / a.max_health);
      let score_b = db * (1.0 + (b.level as f32 / tank.level.max(1) as f32)) * (b.health / b.max_health);
      score_a.partial_cmp(&score_b).unwrap()
    });

    let mut current_shape_id = None;
    let mut nearest_shape = None;

    if self.pause_timer <= 0.0 {
      let best_shape = world
        .shapes
        .iter()
        .filter(|(_, s)| {
          if s.max_health > 200.0 {
            let ttk_seconds = s.health / dps;
            ttk_seconds < 60.0
          } else {
            true
          }
        })
        .min_by(|(_, a), (_, b)| {
          let da = pos.distance_squared(Vec2::new(a.x, a.y)).sqrt();
          let db = pos.distance_squared(Vec2::new(b.x, b.y)).sqrt();

          let score_a = ((a.health / dps) * 6.0 + da * 5.0) / a.xp.max(1) as f32;
          let score_b = ((b.health / dps) * 6.0 + db * 5.0) / b.xp.max(1) as f32;

          score_a.partial_cmp(&score_b).unwrap_or(std::cmp::Ordering::Equal)
        });

      if let Some((&id, shape)) = best_shape {
        current_shape_id = Some(id);
        nearest_shape = Some(shape);
      }
    }

    if let Some(last_id) = self.last_target_id {
      if let Some(curr_id) = current_shape_id {
        if last_id != curr_id && rng.random_bool(0.60) {
          self.pause_timer = rng.random_range(0.3..0.9);
          current_shape_id = None;
          nearest_shape = None;
        }
      } else if nearest_tank.is_none() && rng.random_bool(0.30) {
        self.pause_timer = rng.random_range(0.5..1.2);
      }
    }
    self.last_target_id = current_shape_id;

    let mut target_pos = None;
    let mut shooting = true;
    let mut is_panicking = false;

    if let Some((_, enemy)) = nearest_tank {
      let e_pos = Vec2::new(enemy.x, enemy.y);
      let delta = e_pos - pos;
      let dist = delta.length_squared().sqrt();

      let outmatched = enemy.level > tank.level + 10;
      let dying = tank.base.health < tank.base.max_health.actual() * 0.4;

      if (outmatched || dying) && dist < 700.0 {
        is_panicking = true;
        tank.i_dir = -delta.normalized();
        target_pos = Some(e_pos);
      } else if dist < 500.0 {
        target_pos = Some(e_pos);
        let (fx, fy) = delta.normalized().split();
        let right = Vec2::new(-fy, fx);
        if enemy.health < tank.base.health {
          tank.i_dir = (delta.normalized() + right * self.strafe_dir * 0.5).normalized();
        } else {
          tank.i_dir = right * self.strafe_dir;
        }
      }
    }

    if target_pos.is_none() {
      if let Some(shape) = nearest_shape {
        let s_pos = Vec2::new(shape.x, shape.y);
        target_pos = Some(s_pos);
        shooting = true;

        let delta = s_pos - pos;
        let dist = delta.length_squared().sqrt();

        let fear_shape = shape.max_health > 50.0 || tank.base.health < tank.base.max_health.actual() * 0.8;
        let base_safe_dist = if fear_shape { 180.0 } else { 70.0 };
        let safe_distance = shape.radius + base_safe_dist + (self.state_timer * 15.0);

        let (fx, fy) = delta.normalized().split();
        let forward = Vec2::new(fx, fy);
        let right = Vec2::new(-fy, fx);

        if dist < safe_distance {
          tank.i_dir = (-forward + right * self.strafe_dir * 0.3).normalized();
        } else if dist > safe_distance + 80.0 {
          tank.i_dir = (forward + right * self.strafe_dir * 0.1).normalized();
        } else {
          let r = rng.random_range(0.0..100.0);

          if r < 90.0 {
            tank.i_dir = Vec2::ZERO;
          } else if r < 95.0 {
            tank.i_dir = (forward * self.strafe_dir * 0.5).normalized();
          } else {
            tank.i_dir = (right * self.strafe_dir * 0.4).normalized();
          }
        }
      } else {
        if self.pause_timer > 0.0 {
          if rng.random_bool(0.7) {
            tank.i_dir = Vec2::ZERO;
            shooting = false;
          } else {
            shooting = rng.random_bool(0.5);
          }
        } else {
          let wander_delta = self.wander_target - pos;
          if wander_delta.length_squared() > 100.0 {
            let (fx, fy) = wander_delta.normalized().split();
            tank.i_dir = (Vec2::new(fx, fy) + Vec2::new(-fy, fx) * self.strafe_dir * 0.2).normalized();
          } else {
            tank.i_dir = Vec2::ZERO;
          }
          shooting = false;
        }
      }
    }

    let mut dodge_vector = Vec2::ZERO;
    let mut danger_close = false;

    for bullet in world.bullets.values() {
      if bullet.owner_id != tank.base.id {
        let b_pos = Vec2::new(bullet.x, bullet.y);
        let b_delta = pos - b_pos;
        let b_dist_sq = b_delta.length_squared();

        if b_dist_sq < 150.0 * 150.0 {
          danger_close = true;
          let b_dist = b_dist_sq.sqrt();
          let repulsion = b_delta.normalized() * (1.0 - (b_dist / 150.0));

          let (rx, ry) = repulsion.split();
          let perp = Vec2::new(-ry, rx) * self.strafe_dir;

          dodge_vector += repulsion + (perp * 0.5);
        }
      }
    }

    if danger_close {
      tank.i_dir = (tank.i_dir * 0.5 + dodge_vector * 2.0).normalized();
      if target_pos.is_none() {
        shooting = true;
      }
    }

    if let Some(t_pos) = target_pos {
      let delta = t_pos - pos;
      let (dx, dy) = delta.split();

      let final_offset = if is_panicking || danger_close { self.aim_offset * 1.5 } else { self.aim_offset };

      let target_angle = dy.atan2(dx) + final_offset;
      tank.i_angle = Angle::radians(target_angle);

      let mouse_dist = delta.length_squared().sqrt().min(400.0);
      tank.i_mouse.pos = pos + Vec2::new(target_angle.cos() * mouse_dist, target_angle.sin() * mouse_dist);
    }

    tank.i_mouse.left = shooting;

    ModuleAction::Keep
  }
}
