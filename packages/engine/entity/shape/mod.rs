use super::EntityBase;
use crate::types::{Rect, Vec2, Xp};

use rand::Rng;

#[repr(u32)]
#[allow(dead_code)]
pub enum ShapeColor {
  Red = 0xFC7677,
  Orange = 0xFFB36B,
  Yellow = 0xFFE869,
  Green = 0x8FE388,
  LightBlue = 0x7FE3D6,
  Blue = 0x768DFC,
  Purple = 0xB38CFC,
  Pink = 0xF7A1D7,
}

pub struct Shape {
  pub base: EntityBase,
  pub name: String,

  pub xp: Xp,
  pub spin_speed: f32,
  pub drift_angle: f32,
  pub drift_timer: f32,
}
impl Shape {
  pub fn update(&mut self, dt: f32, bounds: Rect) {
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

  pub fn take_damage(&mut self, damage: f32) -> bool {
    if self.base.health <= 0.0 {
      return false;
    }
    self.base.health -= damage;
    self.base.health = self.base.health.max(0.0);
    self.base.health <= 0.0
  }
}

use std::ops::{Deref, DerefMut};
impl Deref for Shape {
  type Target = EntityBase;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for Shape {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}
