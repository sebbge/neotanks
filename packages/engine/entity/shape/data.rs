use super::base::{Entity, Increaseable};
use crate::types::{
  Xp,
  geo::{Angle, AngularVelocity, Radians},
};

#[non_exhaustive]
pub struct ShapeData {
  pub base: Entity,
  pub name: String,

  pub xp: Xp,
  pub spin_speed: AngularVelocity,
  pub drift_angle: Angle<Radians>,
  pub drift_timer: f32,
  pub death_timer: f32,
}
impl ShapeData {
  pub(crate) fn hitbox_radius(&self) -> f32 {
    self.base.bbox.radius * 1.0
  }

  pub(crate) fn take_damage(&mut self, damage: Increaseable<f32>) -> bool {
    if self.base.health <= 0.0 {
      return false;
    }
    self.base.health -= damage.actual();
    self.base.health = self.base.health.max(0.0);
    self.base.health <= 0.0
  }
}
