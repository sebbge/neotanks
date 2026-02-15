use std::ops::Deref;

pub mod geo;

pub type Radius = f32;
pub type Id = u32;
pub type ModelId = u16;
pub type Xp = u32;
pub type Level = u8;

pub struct Mass(f32);
impl Mass {
  pub fn new(mass: f32) -> Self {
    if mass > 0.0 { Self(1.0 / mass) } else { Self(0.0) }
  }
}
impl Deref for Mass {
  type Target = f32;
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

#[derive(Default, Clone, Copy)]
pub struct MouseInput {
  pub pos: geo::Vec2,
  pub left: bool,
  pub right: bool,
}

#[derive(Default)]
pub struct Incr<T: Copy>(T, T);
impl<T: Copy> Incr<T> {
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
impl Incr<f32> {
  const STAT_MULTIPLIER: f32 = crate::entity::base::STAT_MULTIPLIER;

  #[inline]
  pub fn stat_increase(&mut self, stat: u8, f: f32) {
    self.1 = self.base() * (1.0 + stat as f32 * Self::STAT_MULTIPLIER * f)
  }

  #[inline]
  pub fn stat_reduce(&mut self, stat: u8, f: f32) {
    self.1 = self.base() / (1.0 + stat as f32 * Self::STAT_MULTIPLIER * f)
  }
}
