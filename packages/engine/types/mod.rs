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

#[derive(Clone, Default)]
pub struct MouseInput {
  pub pos: geo::Vec2,
  pub left: bool,
  pub right: bool,
}
