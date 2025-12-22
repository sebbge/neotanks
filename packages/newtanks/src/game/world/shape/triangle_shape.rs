use super::{Shape, ShapeColor, ShapeType};
use crate::{InvMass, Vec2};
use rand::Rng;

impl Shape {
  pub fn new_triangle(pos: Vec2) -> Self {
    let mut rng = rand::rng();

    let health = 24.0;
    let damage = 12.0;
    let xp_value = 25;
    let mass = 4.0;

    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Triangle,
      name: String::from("Triangle"),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      radius: 24.0,
      imass: InvMass::new(mass),
      health,
      max_health: health,
      xp_value,
      damage,
      color: ShapeColor::Red as u32,
      spin_speed: rng.random_range(-0.3..0.3),
      drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.random_range(3.0..8.0),
    }
  }
}
