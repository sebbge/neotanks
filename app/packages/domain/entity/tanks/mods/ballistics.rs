use crate::entity::bullets::mods::Projectile;
use crate::entity::tanks::mods::BasicMovement;
use engine::meta::tank_module::{ShotProfile, TankData, Vec2};

#[derive(Clone, Copy)]
pub struct Ballistics {
  v0: f32,
  v_inf: f32,
  max_ticks: f32,
  muzzle: f32,
}
impl Ballistics {
  const MUZZLE: f32 = 1.3;
  const SCAN_TICKS: f32 = 2.0;
  const SOLVE_STEPS: usize = 20;

  pub fn new(shot: &ShotProfile, muzzle: f32, dt: f32) -> Self {
    Self { v0: shot.initial_speed, v_inf: shot.speed, max_ticks: shot.max_age / dt.max(1e-3), muzzle }
  }

  pub fn of(tank: &TankData, dt: f32) -> Self {
    Self::new(&tank.shot, tank.bbox.radius * Self::MUZZLE, dt)
  }

  pub fn travel(&self, ticks: f32) -> f32 {
    let t = ticks.max(0.0);
    self.muzzle
      + t * self.v_inf
      + (self.v0 - self.v_inf) * (1.0 - Projectile::FRICTION.powf(t)) / (1.0 - Projectile::FRICTION)
  }

  pub fn range(&self) -> f32 {
    self.travel(self.max_ticks)
  }

  pub fn ticks_to(&self, dist: f32) -> Option<f32> {
    if dist <= self.muzzle {
      return Some(0.0);
    }
    if dist > self.range() {
      return None;
    }
    let (mut lo, mut hi) = (0.0, self.max_ticks);
    for _ in 0..Self::SOLVE_STEPS {
      let mid = (lo + hi) * 0.5;
      if self.travel(mid) < dist {
        lo = mid;
      } else {
        hi = mid;
      }
    }
    Some((lo + hi) * 0.5)
  }

  pub fn intercept(&self, from: Vec2, target: Vec2, vel: Vec2) -> Option<f32> {
    let gap = |t: f32| self.travel(t) - (target + vel * t - from).length();
    if gap(0.0) >= 0.0 {
      return Some(0.0);
    }
    let mut lo = 0.0;
    while lo < self.max_ticks {
      let hi = (lo + Self::SCAN_TICKS).min(self.max_ticks);
      if gap(hi) >= 0.0 {
        let (mut a, mut b) = (lo, hi);
        for _ in 0..Self::SOLVE_STEPS {
          let mid = (a + b) * 0.5;
          if gap(mid) < 0.0 {
            a = mid;
          } else {
            b = mid;
          }
        }
        return Some((a + b) * 0.5);
      }
      lo = hi;
    }
    None
  }

  pub fn lead(&self, from: Vec2, target: Vec2, vel: Vec2) -> (Vec2, bool) {
    match self.intercept(from, target, vel) {
      Some(t) => (target + vel * t, true),
      None => {
        let t = self.ticks_to((target - from).length()).unwrap_or(self.max_ticks);
        (target + vel * t, false)
      }
    }
  }

  pub fn drive(vel: Vec2, accel: f32, dir: Vec2, ticks: f32) -> Vec2 {
    let friction = BasicMovement::FRICTION;
    let w_inf = dir * (accel / (1.0 - friction));
    let w0 = vel + dir * accel;
    w_inf * ticks + (w0 - w_inf) * ((1.0 - friction.powf(ticks)) / (1.0 - friction))
  }

  pub fn top_speed(accel: f32) -> f32 {
    accel / (1.0 - BasicMovement::FRICTION)
  }

  pub fn segment_gap(r0: Vec2, r1: Vec2) -> f32 {
    let d = r1 - r0;
    let len2 = d.length_squared();
    if len2 <= f32::EPSILON {
      return r0.length();
    }
    let t = (-r0.dot(d) / len2).clamp(0.0, 1.0);
    (r0 + d * t).length()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const DT: f32 = 1.0 / 25.0;

  fn basic() -> ShotProfile {
    ShotProfile { initial_speed: 50.0, speed: 20.0, damage: 7.0, health: 2.0, max_age: 3.0 }
  }

  fn step(pos: &mut Vec2, vel: &mut Vec2, dir: Vec2, speed: f32) {
    *pos += *vel;
    *vel *= Projectile::FRICTION;
    *vel += dir * (speed * Projectile::PROPULSION);
  }

  #[test]
  fn travel_matches_projectile_integration() {
    let shot = basic();
    let b = Ballistics::new(&shot, 0.0, DT);
    let dir = Vec2::new(1.0, 0.0);
    let (mut pos, mut vel) = (Vec2::ZERO, dir * shot.initial_speed);
    for n in 1..=75 {
      step(&mut pos, &mut vel, dir, shot.speed);
      let expected = b.travel(n as f32);
      assert!((pos.length() - expected).abs() < 0.01, "tick {n}: {} vs {expected}", pos.length());
    }
  }

  #[test]
  fn drive_matches_tank_movement() {
    let accel = 2.55;
    let dir = Vec2::new(0.0, 1.0);
    let start = Vec2::new(3.0, -2.0);
    let (mut pos, mut vel) = (Vec2::ZERO, start);
    for n in 1..=30 {
      vel += dir * accel;
      pos += vel;
      vel *= BasicMovement::FRICTION;
      let expected = Ballistics::drive(start, accel, dir, n as f32);
      assert!((pos - expected).length() < 0.01, "tick {n}");
    }
  }

  #[test]
  fn lead_hits_constant_velocity_targets() {
    let shot = basic();
    let muzzle = 64.0;
    let b = Ballistics::new(&shot, muzzle, DT);
    let radius = 50.0;
    let mut hits = 0;
    let mut total = 0;
    for i in 0..24 {
      for dist in [300.0, 600.0, 900.0, 1200.0] {
        let heading = i as f32 * 0.27;
        let target_vel = Vec2::new(heading.cos(), heading.sin()) * 23.0;
        let mut target = Vec2::new(dist, 0.0).rotate(engine::types::Angle::radians(i as f32 * 0.5));
        let (aim, reachable) = b.lead(Vec2::ZERO, target, target_vel);
        if !reachable {
          continue;
        }
        total += 1;
        let dir = aim.normalized();
        let (mut pos, mut vel) = (dir * muzzle, dir * shot.initial_speed);
        let mut best = f32::MAX;
        for _ in 0..75 {
          let prev = pos - target;
          step(&mut pos, &mut vel, dir, shot.speed);
          target += target_vel;
          best = best.min(Ballistics::segment_gap(prev, pos - target));
        }
        if best < radius {
          hits += 1;
        }
      }
    }
    assert!(total > 0);
    assert!(hits * 100 >= total * 95, "{hits}/{total}");
  }
}
