pub mod module;
pub mod physics;

pub const STAT_MULTIPLIER: f32 = 0.1;

use crate::types::geo::{Angle, RPoly, Radians, Vec2};
use crate::types::{Id, Incr, Mass};
#[non_exhaustive]
pub struct Entity {
  pub id: Id,
  pub pos: Vec2,
  pub vel: Vec2,
  pub angle: Angle<Radians>,
  pub mass: Mass,
  pub color: u32,
  pub health: f32,
  pub max_health: Incr<f32>,
  pub damage: Incr<f32>,
  pub bbox: RPoly,
}
impl Entity {
  #[inline]
  pub fn is_dead(&self) -> bool {
    self.health <= 0.0
  }

  #[inline]
  pub fn take_damage(&mut self, damage: f32) {
    if !self.is_dead() {
      self.health = (self.health - damage).max(0.0);
    }
  }

  #[inline]
  pub fn overlaps(&self, other: &Entity) -> bool {
    let d = self.pos - other.pos;
    let min = self.bbox.radius + other.bbox.radius;
    d.length_squared() < min * min
  }
}
