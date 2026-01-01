use crate::types::{Id, InvMass, Radius, Vec2};

pub mod behavior;

#[non_exhaustive]
pub struct Entity {
  pub id: Id,
  pub pos: Vec2,
  pub vel: Vec2,
  pub angle: f32,
  pub mass: InvMass,
  pub color: u32,
  pub health: f32,
  pub max_health: Increaseable<f32>,
  pub damage: Increaseable<f32>,
  pub bbox: BoundingBox,
}

#[non_exhaustive]
#[derive(Clone)]
pub struct BoundingBox {
  pub radius: Radius,
  pub sides: Option<u8>,
}
impl BoundingBox {
  pub const fn circle(radius: Radius) -> Self {
    Self { radius, sides: None }
  }

  const fn rpoly(radius: Radius, sides: u8) -> Self {
    assert!(sides >= 3, "a polygon must have at least three sides");
    Self {
      radius,
      sides: Some(sides),
    }
  }

  pub const fn triangle(radius: Radius) -> Self {
    Self::rpoly(radius, 3)
  }

  pub const fn square(radius: Radius) -> Self {
    Self::rpoly(radius, 4)
  }

  pub const fn pentagon(radius: Radius) -> Self {
    Self::rpoly(radius, 5)
  }

  pub const fn hexagon(radius: Radius) -> Self {
    Self::rpoly(radius, 6)
  }
}

#[derive(Clone, Copy)]
pub struct Increaseable<T: Copy>(T, T);
impl<T: Copy> Increaseable<T> {
  pub fn new(base: T) -> Self {
    Self(base, base)
  }

  pub fn set(&mut self, new: T) {
    self.1 = new
  }

  pub fn base(&self) -> T {
    self.0
  }

  pub fn actual(&self) -> T {
    self.1
  }
}
impl Increaseable<f32> {
  const STAT_MULTIPLIER: f32 = 0.1;

  pub fn stat_increase(&mut self, stat: u8, salt: f32) {
    self.1 = self.base() * (1.0 + stat as f32 * Self::STAT_MULTIPLIER * salt)
  }

  pub fn stat_reduce(&mut self, stat: u8, salt: f32) {
    self.1 = self.base() / (1.0 + stat as f32 * Self::STAT_MULTIPLIER * salt)
  }
}
