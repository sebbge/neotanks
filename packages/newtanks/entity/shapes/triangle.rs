use super::ShapeColor;
use engine::entity::shape::{Shape, ShapeFactory, ShapeModel};
use engine::types::geo::{RPoly, Vec2};

pub struct Triangle(pub Shape);
impl ShapeFactory for Triangle {
  const MODEL: ShapeModel = ShapeModel {
    id: crate::shape_id,
    name: "Triangle",
    mass: 6.0,
    color: ShapeColor::Red as u32,
    max_health: 20.0,
    damage: 12.0,
    bbox: RPoly::triangle(26.0),
    xp_value: 25,
    min_speed: -0.3,
    max_speed: 0.3,
  };

  type Params = Vec2;
  fn new(pos: Self::Params) -> Self {
    Self(Self::MODEL.create(pos))
  }
}
