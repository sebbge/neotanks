use super::ShapeColor;
use engine::entity::{
  base::BoundingBox,
  shape::{Shape, ShapeFactory, ShapeModel},
};

pub struct Pentagon(pub Shape);
impl ShapeFactory for Pentagon {
  const MODEL: ShapeModel = ShapeModel {
    id: crate::shape_id,
    name: "Pentagon",
    mass: 8.0,
    color: ShapeColor::Blue as u32,
    max_health: 116.0,
    damage: 20.0,
    bbox: BoundingBox::pentagon(40.0),
    xp_value: 130,
    min_speed: -0.2,
    max_speed: 0.2,
  };

  type Params = engine::types::Vec2;
  fn new(pos: Self::Params) -> Self {
    Self(Self::MODEL.create(pos))
  }
}
