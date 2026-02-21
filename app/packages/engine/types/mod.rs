mod geo;
pub use geo::*;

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

pub struct Stat {
  pub value: u8,
  pub max: u8,
  pub scale: f32,
}
impl Stat {
  pub fn upgrade(&mut self) {
    self.value = (self.value + 1).min(self.max);
  }
  pub fn value(&self) -> u8 {
    self.value
  }

  pub fn apply_to(&self, value: &mut Incr<f32>) {
    value.set(value.base() + self.value as f32 * self.scale);
  }

  pub fn scale(&self, value: &mut Incr<f32>) {
    value.set(value.base() * (1.0 + self.value as f32 * self.scale));
  }
}
impl Default for Stat {
  fn default() -> Self {
    Self { value: 0, max: 7, scale: 1.0 }
  }
}
