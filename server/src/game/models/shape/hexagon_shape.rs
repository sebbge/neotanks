#![allow(unused)]
use super::{Shape, ShapeType};
use crate::game::Vec2;
use rand::Rng;

//TODO
impl Shape {
  pub fn new_hexagon(pos: Vec2) -> Self {
    let mut rng = rand::thread_rng();

    let health = 110.0;
    let damage = 20.0;
    let xp_value = 130;

    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Hexagon,
      pos,
      vel: Vec2::ZERO,
      angle: rng.gen_range(0.0..std::f32::consts::TAU),
      radius: 40.0,
      health,
      max_health: health,
      xp_value,
      damage,
      color: 0x768DFC,
      spin_speed: rng.gen_range(-0.2..0.2),
      drift_angle: rng.gen_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.gen_range(3.0..8.0),
    }
  }
}
