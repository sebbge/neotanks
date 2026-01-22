use super::base;
mod model;
pub use model::{ShapeFactory, ShapeModel};
mod physics;
pub use physics::ShapeContext;

use crate::types::Xp;
use crate::types::geo::{Angle, AngularVelocity, Radians};

#[non_exhaustive]
pub struct Shape {
  pub data: ShapeData,
  // pub behaviors: bool,
}
impl Shape {
  pub const DEATH_TIMER: f32 = 0.25;
}

#[non_exhaustive]
pub struct ShapeData {
  pub base: base::Entity,
  pub name: String,

  pub xp: Xp,
  pub spin_speed: AngularVelocity,
  pub drift_angle: Angle<Radians>,
  pub drift_timer: f32,
  pub death_timer: f32,
}
