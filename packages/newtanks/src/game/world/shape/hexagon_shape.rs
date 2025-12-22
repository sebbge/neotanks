use super::{Shape, ShapeColor, ShapeType};
use crate::{InvMass, Vec2};
use rand::Rng;

impl Shape {
  pub fn new_hexagon(pos: Vec2) -> Self {
    let mut rng = rand::rng();

    let health = 2200.0;
    let damage = 22.0;
    let xp_value = 1500;
    let mass = 12.0;

    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Hexagon,
      name: String::from("Hexagon"),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      radius: 40.0,
      imass: InvMass::new(mass),
      health,
      max_health: health,
      xp_value,
      damage,
      color: ShapeColor::Purple as u32,
      spin_speed: rng.random_range(-0.2..0.2),
      drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.random_range(3.0..8.0),
    }
  }
}
