use super::ShapeColor;
use engine::entity::shape::factory::*;

use crate::modules::{common::damage::BasicDamage, shape::Drift};

pub struct Hexagon;
impl ShapeFactory for Hexagon {
  const MODEL: ShapeModel = ShapeModel {
    name: "Hexagon",
    mass: 16.0,
    color: ShapeColor::Purple as u32,
    max_health: 2200.0,
    damage: 22.0,
    bbox: RPoly::hexagon(40.0),
    xp_value: 1500,
    min_speed: -0.2,
    max_speed: 0.2,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
