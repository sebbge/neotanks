use crate::types::{Id, InvMass, Radius, Side, Vec2};

pub struct EntityBase {
  pub id: Id,
  pub pos: Vec2,
  pub vel: Vec2,
  pub angle: f32,
  pub mass: InvMass,
  pub color: u32,
  pub health: f32,
  pub max_health: f32,
  pub damage: f32,
  pub bbox: BoundingBox,
}

#[non_exhaustive]
pub struct BoundingBox {
  pub radius: Radius,
  pub sides: Option<u8>,
}
impl BoundingBox {
  pub fn circle(radius: Radius) -> Self {
    Self { radius, sides: None }
  }

  fn rpoly(radius: Radius, sides: u8) -> Self {
    assert!(sides >= 3, "a polygon must have at least three sides");
    Self {
      radius,
      sides: Some(sides),
    }
  }

  pub fn triangle(side: Side) -> Self {
    Self::rpoly(side, 3)
  }
  pub fn square(side: Side) -> Self {
    Self::rpoly(side, 4)
  }
  pub fn pentagon(side: Side) -> Self {
    Self::rpoly(side, 5)
  }
  pub fn hexagon(side: Side) -> Self {
    Self::rpoly(side, 6)
  }
}
