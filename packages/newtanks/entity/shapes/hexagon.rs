use super::ShapeColor;
use engine::entity::{
  base::BoundingBox,
  shape::{Shape, ShapeFactory, ShapeModel},
};

pub struct Hexagon(pub Shape);
impl ShapeFactory for Hexagon {
  const MODEL: ShapeModel = ShapeModel {
    id: crate::shape_id,
    name: "Hexagon",
    mass: 12.0,
    color: ShapeColor::Purple as u32,
    max_health: 2200.0,
    damage: 22.0,
    bbox: BoundingBox::hexagon(40.0),
    xp_value: 1500,
    min_speed: -0.2,
    max_speed: 0.2,
  };

  type Params = engine::types::Vec2;
  fn new(pos: Self::Params) -> Self {
    Self(Self::MODEL.create(pos))
  }
}
