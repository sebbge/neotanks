use super::ShapeColor;
use engine::entity::{
  base::BoundingBox,
  shape::{Shape, ShapeFactory, ShapeModel},
};

pub struct Square(pub Shape);
impl ShapeFactory for Square {
  const MODEL: ShapeModel = ShapeModel {
    id: crate::shape_id,
    name: "Square",
    mass: 1.0,
    color: ShapeColor::Yellow as u32,
    max_health: 8.0,
    damage: 8.0,
    bbox: BoundingBox::square(20.0),
    xp_value: 10,
    min_speed: -0.5,
    max_speed: 0.5,
  };

  type Params = engine::types::Vec2;
  fn new(pos: Self::Params) -> Self {
    Self(Self::MODEL.create(pos))
  }
}
