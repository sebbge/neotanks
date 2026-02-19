use super::ShapeColor;
use engine::entity::shape::factory::*;

use crate::modules::{common::damage::BasicDamage, shape::Drift};

pub struct Square;
impl ShapeFactory for Square {
  const MODEL: ShapeModel = ShapeModel {
    name: "Square",
    bbox: RPoly::square(22.0),
    color: ShapeColor::Yellow as u32,
    mass: 12.0,
    max_health: 10.0,
    damage: 2.0,
    value: 10,
    absorb: 1.0,
    push: 8.0,
    min_speed: -0.5,
    max_speed: 0.5,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
