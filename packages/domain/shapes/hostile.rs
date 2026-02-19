use super::*;
// ============================ //

pub struct Crasher;
impl ShapeFactory for Crasher {
  const MODEL: ShapeModel = ShapeModel {
    name: "Triangle",
    bbox: RPoly::triangle(26.0),
    color: ShapeColor::Red as u32,
    max_health: 30.0,
    damage: 2.0,
    value: 25,
    absorb: 1.0,
    push: 8.0,
    min_speed: -0.3,
    max_speed: 0.3,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
