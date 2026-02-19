use super::ShapeColor;
use engine::entity::shape::factory::*;

use crate::modules::{common::damage::BasicDamage, shape::Drift};

pub struct Hexagon;
impl ShapeFactory for Hexagon {
  const MODEL: ShapeModel = ShapeModel {
    name: "Hexagon",
    bbox: RPoly::hexagon(40.0),
    color: ShapeColor::Purple as u32,
    mass: 24.0,
    max_health: 3000.0,
    damage: 5.0,
    value: 1500,
    absorb: 0.05,
    push: 11.0,
    min_speed: -0.2,
    max_speed: 0.2,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
