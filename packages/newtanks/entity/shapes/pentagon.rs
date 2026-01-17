use super::ShapeColor;
use engine::entity::shape::{Shape, ShapeFactory, ShapeModel};
use engine::types::geo::{RPoly, Vec2};

pub struct Pentagon(pub Shape);
impl ShapeFactory for Pentagon {
  const MODEL: ShapeModel = ShapeModel {
    id: crate::shape_id,
    name: "Pentagon",
    mass: 12.0,
    color: ShapeColor::Blue as u32,
    max_health: 116.0,
    damage: 18.0,
    bbox: RPoly::pentagon(40.0),
    xp_value: 130,
    min_speed: -0.2,
    max_speed: 0.2,
  };

  type Params = Vec2;
  fn new(pos: Self::Params) -> Self {
    Self(Self::MODEL.create(pos))
  }
}
