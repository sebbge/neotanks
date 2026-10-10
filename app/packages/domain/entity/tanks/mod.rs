use super::bullets::mods::*;
use super::common::mods::*;
use engine::meta::bullet_factory::*;
use engine::meta::tank_factory::*;
pub mod mods;
use mods::*;

// ============================ //
// # classifications
mod a;
pub use a::*;
mod b;
pub use b::*;
mod c;
pub use c::*;
mod dev;
pub use dev::*;

// ============================ //
// # utils
#[derive(Clone, Copy)] //TODO: teams
#[repr(u32)]
#[allow(unused)]
pub enum TankColor {
  Red = 0xF45B5D,
  Green = 0x63D471,
  Blue = 0x5F79F2,
  Yellow = 0xFFD93D,
  Purple = 0xA56CF2,
}

#[allow(unused)]
pub enum TankFov {
  Nearest,
  Near,
  Mid,
  Far,
  Furthest,
}
impl TankFov {
  pub const fn scale(&self) -> f32 {
    const SYNC_BASE_FOV: f32 = 0.55;

    match self {
      Self::Nearest => SYNC_BASE_FOV,
      Self::Near => 0.495,
      Self::Mid => 0.44,
      Self::Far => 0.385,
      Self::Furthest => 0.33,
    }
  }
  pub fn multiplier(&self) -> f32 {
    match self {
      Self::Nearest => 1.2,
      Self::Near => 1.0,
      Self::Mid => 0.8,
      Self::Far => 0.6,
      Self::Furthest => 0.4,
    }
  }
}
