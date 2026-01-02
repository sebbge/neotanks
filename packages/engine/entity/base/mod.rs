use crate::types::{Angle, Id, Mass, Radians, Radius, Vec2};

pub mod behavior;

#[non_exhaustive]
pub struct Entity {
  pub id: Id,
  pub pos: Vec2,
  pub vel: Vec2,
  pub angle: Angle<Radians>,
  pub mass: Mass,
  pub color: u32,
  pub health: f32,
  pub max_health: Increaseable<f32>,
  pub damage: Increaseable<f32>,
  pub bbox: BoundingBox,
}

#[derive(Clone)]
#[non_exhaustive]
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

#[derive(Clone)]
#[non_exhaustive]
pub struct IPoly {
  pub radius: Radius,
  pub vertices: &'static [Vec2], // [-1, 1]
}
impl IPoly {
  const RECT_VERTS: &[Vec2] = &[
    Vec2::new(-1.0, -0.4),
    Vec2::new(1.0, -0.4),
    Vec2::new(1.0, 0.4),
    Vec2::new(-1.0, 0.4),
  ];

  const STAR_VERTS: &[Vec2] = &{
    const INNER: f32 = 0.45;
    [
      Vec2::new(0.0, -1.0),
      Vec2::new(INNER, -INNER),
      Vec2::new(1.0, 0.0),
      Vec2::new(INNER, INNER),
      Vec2::new(0.0, 1.0),
      Vec2::new(-INNER, INNER),
      Vec2::new(-1.0, 0.0),
      Vec2::new(-INNER, -INNER),
    ]
  };

  pub const fn new(radius: Radius, vertices: &'static [Vec2]) -> Self {
    assert!(vertices.len() >= 3, "a polygon must have at least three vertices");
    Self { radius, vertices }
  }

  pub const fn rectangle(radius: Radius) -> Self {
    Self::new(radius, Self::RECT_VERTS)
  }

  pub const fn star(radius: Radius) -> Self {
    Self::new(radius, Self::STAR_VERTS)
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

  #[inline]
  pub fn base(&self) -> T {
    self.0
  }

  #[inline]
  pub fn actual(&self) -> T {
    self.1
  }
}
impl Increaseable<f32> {
  const STAT_MULTIPLIER: f32 = 0.1;

  #[inline]
  pub fn stat_increase(&mut self, stat: u8, salt: f32) {
    self.1 = self.base() * (1.0 + stat as f32 * Self::STAT_MULTIPLIER * salt)
  }

  #[inline]
  pub fn stat_reduce(&mut self, stat: u8, salt: f32) {
    self.1 = self.base() / (1.0 + stat as f32 * Self::STAT_MULTIPLIER * salt)
  }
}
