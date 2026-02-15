use super::ShapeColor;
use engine::entity::shape::factory::*;

use crate::modules::{common::damage::BasicDamage, shape::Drift};

pub struct Square;
impl ShapeFactory for Square {
  const MODEL: ShapeModel = ShapeModel {
    name: "Square",
    mass: 2.0,
    color: ShapeColor::Yellow as u32,
    max_health: 8.0,
    damage: 8.0,
    bbox: RPoly::square(22.0),
    xp_value: 10,
    min_speed: -0.5,
    max_speed: 0.5,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
