use crate::{InvMass, Radius, Rect, Vec2};
use rand::Rng;

mod hexagon_shape;
mod pentagon_shape;
mod square_shape;
mod triangle_shape;

#[repr(u8)]
#[derive(Clone, Debug, Copy, PartialEq, Eq)]
pub enum ShapeType {
  Square = 0,
  Triangle = 1,
  Pentagon = 2,
  Hexagon = 3,
}

#[repr(u32)]
#[allow(dead_code)]
enum ShapeColor {
  Red = 0xFC7677,
  Orange = 0xFFB36B,
  Yellow = 0xFFE869,
  Green = 0x8FE388,
  LightBlue = 0x7FE3D6,
  Blue = 0x768DFC,
  Purple = 0xB38CFC,
  Pink = 0xF7A1D7,
}

#[derive(Clone)]
pub struct Shape {
  pub id: u32,
  pub shape_type: ShapeType,
  pub pos: Vec2,
  pub vel: Vec2,
  pub imass: InvMass,
  pub angle: f32,
  pub radius: Radius,
  pub color: u32,
  pub health: f32,
  pub max_health: f32,
  pub damage: f32,
  pub xp_value: u32,
  pub spin_speed: f32,
  pub drift_angle: f32,
  pub drift_timer: f32,
}

impl Shape {
  pub fn update(&mut self, dt: f32, bounds: Rect) {
    self.angle += self.spin_speed * dt;

    self.drift_timer -= dt;
    if self.drift_timer <= 0.0 {
      let mut rng = rand::rng();
      self.drift_angle = rng.random_range(0.0..std::f32::consts::TAU);
      self.drift_timer = rng.random_range(12.0..24.0);
    }

    // drift
    let drift_speed = 12.0;
    self.vel += Vec2::from_angle_scaled(self.drift_angle, drift_speed * dt);

    // move
    self.pos += self.vel * dt;

    // friction
    let friction = 3.0;
    self.vel *= 1.0 / (1.0 + friction * dt);

    self.pos = bounds.clamp_circle(self.pos, self.radius);
  }

  pub fn hitbox_radius(&self) -> f32 {
    self.radius * 1.0
  }

  pub fn take_damage(&mut self, damage: f32) -> bool {
    if self.health <= 0.0 {
      return false;
    }
    self.health -= damage;
    self.health = self.health.max(0.0);
    self.health <= 0.0
  }
}
