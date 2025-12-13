use crate::game::Vec2;
use rand::Rng;

const SHAPE_SQUARE_HEALTH: f32 = 16.0;
const SHAPE_SQUARE_XP: u32 = 10;
const SHAPE_SQUARE_DAMAGE: f32 = 4.0;

const SHAPE_TRIANGLE_HEALTH: f32 = 48.0;
const SHAPE_TRIANGLE_XP: u32 = 25;
const SHAPE_TRIANGLE_DAMAGE: f32 = 8.0;

const SHAPE_PENTAGON_HEALTH: f32 = 248.0;
const SHAPE_PENTAGON_XP: u32 = 130;
const SHAPE_PENTAGON_DAMAGE: f32 = 10.0;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeType {
  Square = 0,
  Triangle = 1,
  Pentagon = 2,
}

#[derive(Debug, Clone)]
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
  pub drift_timer: f32, // until next change
}

impl Shape {
  pub fn new_square(pos: Vec2) -> Self {
    let mut rng = rand::thread_rng();
    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Square,
      pos,
      vel: Vec2::default(),
      angle: rng.gen_range(0.0..std::f32::consts::TAU),
      radius: 20.0,
      health: SHAPE_SQUARE_HEALTH,
      max_health: SHAPE_SQUARE_HEALTH,
      xp_value: SHAPE_SQUARE_XP,
      damage: SHAPE_SQUARE_DAMAGE,
      color: 0xFFE869, // yellow
      spin_speed: rng.gen_range(-0.5..0.5),
      drift_angle: rng.gen_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.gen_range(3.0..8.0),
    }
  }

  pub fn new_triangle(pos: Vec2) -> Self {
    let mut rng = rand::thread_rng();
    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Triangle,
      pos,
      vel: Vec2::default(),
      angle: rng.gen_range(0.0..std::f32::consts::TAU),
      radius: 24.0,
      health: SHAPE_TRIANGLE_HEALTH,
      max_health: SHAPE_TRIANGLE_HEALTH,
      xp_value: SHAPE_TRIANGLE_XP,
      damage: SHAPE_TRIANGLE_DAMAGE,
      color: 0xFC7677, // pale red
      spin_speed: rng.gen_range(-0.3..0.3),
      drift_angle: rng.gen_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.gen_range(3.0..8.0),
    }
  }

  pub fn new_pentagon(pos: Vec2) -> Self {
    let mut rng = rand::thread_rng();
    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Pentagon,
      pos,
      vel: Vec2::default(),
      angle: rng.gen_range(0.0..std::f32::consts::TAU),
      radius: 40.0,
      health: SHAPE_PENTAGON_HEALTH,
      max_health: SHAPE_PENTAGON_HEALTH,
      xp_value: SHAPE_PENTAGON_XP,
      damage: SHAPE_PENTAGON_DAMAGE,
      color: 0x768DFC, // blue
      spin_speed: rng.gen_range(-0.2..0.2),
      drift_angle: rng.gen_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.gen_range(3.0..8.0),
    }
  }

  pub fn update(&mut self, dt: f32) {
    self.angle += self.spin_speed * dt;

    self.drift_timer -= dt;
    if self.drift_timer <= 0.0 {
      let mut rng = rand::thread_rng();
      self.drift_angle = rng.gen_range(0.0..std::f32::consts::TAU);
      self.drift_timer = rng.gen_range(12.0..24.0);
    }

    // apply
    let drift_speed = 12.0;
    self.vel.x += self.drift_angle.cos() * drift_speed * dt;
    self.vel.y += self.drift_angle.sin() * drift_speed * dt;

    self.pos.x += self.vel.x * dt;
    self.pos.y += self.vel.y * dt;

    let friction = 3.0;
    self.vel.x *= 1.0 / (1.0 + friction * dt);
    self.vel.y *= 1.0 / (1.0 + friction * dt);

    self.pos.x = self.pos.x.clamp(self.radius, crate::WORLD_SIZE - self.radius);
    self.pos.y = self.pos.y.clamp(self.radius, crate::WORLD_SIZE - self.radius);
  }

  pub fn mass(&self) -> f32 {
    match self.shape_type {
      ShapeType::Square => 1.0,
      ShapeType::Triangle => 1.5,
      ShapeType::Pentagon => 4.0,
    }
  }

  pub fn hitbox_radius(&self) -> f32 {
    self.radius * 0.8
  }

  pub fn take_damage(&mut self, damage: f32) -> bool {
    if self.health <= 0.0 {
      return false;
    }
    self.health -= damage;
    self.health <= 0.0
  }
}
