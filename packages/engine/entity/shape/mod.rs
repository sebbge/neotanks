pub mod factory;
pub mod module;

use super::base;
mod physics;

use crate::types::Xp;
use crate::types::geo::{Angle, AngularVelocity, Radians};

use module::ShapeModule;
#[non_exhaustive]
pub struct Shape {
  pub data: ShapeData,
  modules: Vec<Box<dyn ShapeModule>>,
}
impl Shape {
  pub const DEATH_TIMER: f32 = 0.25;
  pub const HIT_TIMER: f32 = 0.04;

  pub fn add_module(&mut self, m: fn() -> Box<dyn ShapeModule>) {
    self.modules.push(m());
  }
}

#[non_exhaustive]
pub struct ShapeData {
  pub base: base::Entity,
  pub name: String,

  pub xp: Xp,
  pub spin_speed: AngularVelocity,
  pub drift_angle: Angle<Radians>,

  pub(crate) t_death: f32,
  pub(crate) t_hit: f32,
}
