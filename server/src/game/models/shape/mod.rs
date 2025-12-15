use crate::game::Vec2;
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

pub struct Shape {
  pub id: u32,
  pub shape_type: ShapeType,
  pub pos: Vec2,
  pub vel: Vec2,
  pub angle: f32,
  pub radius: f32,
  pub health: f32,
  pub max_health: f32,
  pub xp_value: u32,
  pub damage: f32,
  pub color: u32,
  pub spin_speed: f32,
  pub drift_angle: f32,
  pub drift_timer: f32,
}

impl Shape {
  pub fn update(&mut self, dt: f32, world_size: f32) {
    self.angle += self.spin_speed * dt;

    self.drift_timer -= dt;
    if self.drift_timer <= 0.0 {
      let mut rng = rand::thread_rng();
      self.drift_angle = rng.gen_range(0.0..std::f32::consts::TAU);
      self.drift_timer = rng.gen_range(12.0..24.0);
    }

    // drift
    let drift_speed = 12.0;
    self.vel.x += self.drift_angle.cos() * drift_speed * dt;
    self.vel.y += self.drift_angle.sin() * drift_speed * dt;

    // move
    self.pos.x += self.vel.x * dt;
    self.pos.y += self.vel.y * dt;

    // friction
    let friction = 3.0;
    self.vel *= 1.0 / (1.0 + friction * dt);

    self.pos.x = self.pos.x.clamp(self.radius, world_size - self.radius);
    self.pos.y = self.pos.y.clamp(self.radius, world_size - self.radius);
  }

  pub fn mass(&self) -> f32 {
    match self.shape_type {
      ShapeType::Square => 1.0,
      ShapeType::Triangle => 1.5,
      ShapeType::Pentagon => 4.0,
      ShapeType::Hexagon => 8.0,
    }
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
