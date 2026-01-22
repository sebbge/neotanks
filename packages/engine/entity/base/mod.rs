use crate::types::geo::{Angle, RPoly, Radians, Vec2};
use crate::types::{Id, Mass};

pub mod behavior;
pub mod physics;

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
  pub bbox: RPoly,
}
impl Entity {
  #[inline]
  pub fn is_dead(&self) -> bool {
    self.health <= 0.0
  }

  #[inline]
  pub fn overlaps(&self, other: &Entity) -> bool {
    let d = self.pos - other.pos;
    let min = self.bbox.radius + other.bbox.radius;
    d.length_squared() < min * min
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
  pub fn stat_increase(&mut self, stat: u8, f: f32) {
    self.1 = self.base() * (1.0 + stat as f32 * Self::STAT_MULTIPLIER * f)
  }

  #[inline]
  pub fn stat_reduce(&mut self, stat: u8, f: f32) {
    self.1 = self.base() / (1.0 + stat as f32 * Self::STAT_MULTIPLIER * f)
  }
}
