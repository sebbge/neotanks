use super::ShapeColor;
use engine::entity::shape::factory::*;

use crate::modules::{common::damage::BasicDamage, shape::Drift};

pub struct Pentagon;
impl ShapeFactory for Pentagon {
  const MODEL: ShapeModel = ShapeModel {
    name: "Pentagon",
    bbox: RPoly::pentagon(40.0),
    color: ShapeColor::Blue as u32,
    mass: 24.0,
    max_health: 100.0,
    damage: 3.0,
    value: 130,
    absorb: 0.5,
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
