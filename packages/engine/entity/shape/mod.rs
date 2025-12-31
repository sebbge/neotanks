use super::base;
use crate::types::{Rect, Vec2, Xp};
use rand::Rng;

pub struct Shape {
  pub base: base::Entity,
  pub name: String,

  pub xp: Xp,
  pub spin_speed: f32,
  pub drift_angle: f32,
  pub drift_timer: f32,
}
impl Shape {
  pub fn update(&mut self, dt: f32, bounds: &Rect) {
    self.base.angle += self.spin_speed * dt;

    self.drift_timer -= dt;
    if self.drift_timer <= 0.0 {
      let mut rng = rand::rng();
      self.drift_angle = rng.random_range(0.0..std::f32::consts::TAU);
      self.drift_timer = rng.random_range(12.0..24.0);
    }

    // drift
    let drift_speed = 12.0;
    self.base.vel += Vec2::from_angle_scaled(self.drift_angle, drift_speed * dt);

    // move
    self.base.pos += self.base.vel * dt;

    // friction
    let friction = 3.0;
    self.base.vel *= 1.0 / (1.0 + friction * dt);

    self.base.pos = bounds.clamp_circle(self.base.pos, self.base.bbox.radius);
  }

  pub fn hitbox_radius(&self) -> f32 {
    self.base.bbox.radius * 1.0
  }

  pub fn take_damage(&mut self, damage: base::Increaseable<f32>) -> bool {
    if self.base.health <= 0.0 {
      return false;
    }
    self.base.health -= damage.actual();
    self.base.health = self.base.health.max(0.0);
    self.base.health <= 0.0
  }
}
