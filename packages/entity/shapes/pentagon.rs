use super::ShapeColor;
use engine::entity::shape::factory::*;

use crate::modules::{common::damage::BasicDamage, shape::Drift};

pub struct Pentagon;
impl ShapeFactory for Pentagon {
  const MODEL: ShapeModel = ShapeModel {
    name: "Pentagon",
    mass: 12.0,
    color: ShapeColor::Blue as u32,
    max_health: 116.0,
    damage: 18.0,
    bbox: RPoly::pentagon(40.0),
    xp_value: 130,
    min_speed: -0.2,
    max_speed: 0.2,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
