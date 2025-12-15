use super::{Shape, ShapeType};
use crate::game::Vec2;
use rand::Rng;

impl Shape {
  pub fn new_square(pos: Vec2) -> Self {
    let mut rng = rand::thread_rng();

    let health = 8.0;
    let damage = 8.0;
    let xp_value = 10;

    Self {
      id: crate::shape_id(),
      shape_type: ShapeType::Square,
      pos,
      vel: Vec2::ZERO,
      angle: rng.gen_range(0.0..std::f32::consts::TAU),
      radius: 20.0,
      health,
      max_health: health,
      xp_value,
      damage,
      color: 0xFFE869,
      spin_speed: rng.gen_range(-0.5..0.5),
      drift_angle: rng.gen_range(0.0..std::f32::consts::TAU),
      drift_timer: rng.gen_range(3.0..8.0),
    }
  }
}
