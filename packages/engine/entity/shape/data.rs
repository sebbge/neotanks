use super::base::Entity;
use crate::types::Xp;

#[non_exhaustive]
pub struct ShapeData {
  pub base: Entity,
  pub name: String,

  pub xp: Xp,
  pub spin_speed: f32,
  pub drift_angle: f32,
  pub drift_timer: f32,
}
