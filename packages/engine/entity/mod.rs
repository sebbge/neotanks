mod base;
pub use base::{BoundingBox, EntityBase};

pub mod bullet;
pub mod shape;
pub mod tank;

const STAT_MULTIPLIER: f32 = 0.1;
pub fn stat_scale(base: f32, stat: u8, salt: f32) -> f32 {
  base * (1.0 + stat as f32 * STAT_MULTIPLIER * salt)
}
