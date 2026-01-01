use super::ShapeColor;
use engine::entity::{
  base::BoundingBox,
  shape::{Shape, ShapeFactory, ShapeModel},
};

pub struct Triangle(pub Shape);
impl ShapeFactory for Triangle {
  const MODEL: ShapeModel = ShapeModel {
    id: crate::shape_id,
    name: "Triangle",
    mass: 4.0,
    color: ShapeColor::Red as u32,
    max_health: 24.0,
    damage: 12.0,
    bbox: BoundingBox::triangle(24.0),
    xp_value: 25,
    min_speed: -0.3,
    max_speed: 0.3,
  };

  type Params = engine::types::Vec2;
  fn new(pos: Self::Params) -> Self {
    Self(Self::MODEL.create(pos))
  }
}
