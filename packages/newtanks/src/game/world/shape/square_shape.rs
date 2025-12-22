use super::{Shape, ShapeColor, ShapeType};
use crate::{InvMass, Vec2};
use rand::Rng;

impl Shape {
  pub fn new_square(pos: Vec2) -> Self {
    let mut rng = rand::rng();

    let health = 8.0;
    let damage = 8.0;
    let xp_value = 10;
    let mass = 1.0;

    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Square,
      name: String::from("Square"),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      radius: 20.0,
      imass: InvMass::new(mass),
      health,
      max_health: health,
      xp_value,
      damage,
      color: ShapeColor::Yellow as u32,
      spin_speed: rng.random_range(-0.5..0.5),
      drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.random_range(3.0..8.0),
    }
  }
}
