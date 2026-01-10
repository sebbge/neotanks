use super::ShapeColor;
use engine::entity::shape::{Shape, ShapeFactory, ShapeModel};
use engine::types::geo::{RPoly, Vec2};

pub struct Square(pub Shape);
impl ShapeFactory for Square {
  const MODEL: ShapeModel = ShapeModel {
    id: crate::shape_id,
    name: "Square",
    mass: 1.0,
    color: ShapeColor::Yellow as u32,
    max_health: 8.0,
    damage: 8.0,
    bbox: RPoly::square(22.0),
    xp_value: 10,
    min_speed: -0.5,
    max_speed: 0.5,
  };

  type Params = Vec2;
  fn new(pos: Self::Params) -> Self {
    Self(Self::MODEL.create(pos))
  }
}
