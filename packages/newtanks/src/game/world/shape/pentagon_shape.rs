use super::{Shape, ShapeColor, ShapeType};
use crate::{InvMass, Vec2};
use rand::Rng;

impl Shape {
  pub fn new_pentagon(pos: Vec2) -> Self {
    let mut rng = rand::rng();

    let health = 116.0;
    let damage = 20.0;
    let xp_value = 130;
    let mass = 8.0;

    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Pentagon,
      name: String::from("Pentagon"),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      radius: 40.0,
      imass: InvMass::new(mass),
      health,
      max_health: health,
      xp_value,
      damage,
      color: ShapeColor::Blue as u32,
      spin_speed: rng.random_range(-0.2..0.2),
      drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.random_range(3.0..8.0),
    }
  }
}
