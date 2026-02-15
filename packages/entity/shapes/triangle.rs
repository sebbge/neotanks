use super::ShapeColor;
use engine::entity::shape::factory::*;

use crate::modules::{common::damage::BasicDamage, shape::Drift};

pub struct Triangle;
impl ShapeFactory for Triangle {
  const MODEL: ShapeModel = ShapeModel {
    name: "Triangle",
    mass: 6.0,
    color: ShapeColor::Red as u32,
    max_health: 20.0,
    damage: 12.0,
    bbox: RPoly::triangle(26.0),
    xp_value: 25,
    min_speed: -0.3,
    max_speed: 0.3,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
