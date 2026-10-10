mod geo;
pub use geo::*;

pub type Team = u8;

pub trait Allegiance {
  fn allied(self, other: Self) -> bool;
}
impl Allegiance for Option<Team> {
  #[inline]
  fn allied(self, other: Self) -> bool {
    self.is_some() && self == other
  }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paint {
  #[default]
  Auto,
  Team(Team),
  Rgb(u32),
}

#[derive(Default, Clone, Copy)]
pub struct MouseInput {
  pub pos: Vec2,
  pub left: bool,
  pub right: bool,
}

#[derive(Default, Debug)]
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
  pub fn grow(&mut self, points: u8, per_point: f32) {
    self.set(self.base() * (1.0 + points as f32 * per_point));
  }
}
