#![allow(unused)]

mod behaviors;

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum TankColor {
  Red = 0xF45B5D,
  Green = 0x63D471,
  Blue = 0x5F79F2,
  Yellow = 0xFFD93D,
  Purple = 0xA56CF2,
}

pub enum TankFov {
  Nearest,
  Near,
  Mid,
  Far,
  Furthest,
}
impl TankFov {
  pub const fn scale(&self) -> f32 {
    match self {
      Self::Nearest => 1.1,
      Self::Near => 1.0,
      Self::Mid => 0.9,
      Self::Far => 0.8,
      Self::Furthest => 0.7,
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

mod cell;
pub use cell::Cell;
mod basic;
pub use basic::Basic;
mod twin;
pub use twin::Twin;

// dev
mod ac;
pub use ac::ArenaCloser;
mod square;
pub use square::Square;

use engine::entity::tank::{TankFactory, TankRenDef};

pub fn render_defs() -> Vec<TankRenDef> {
  vec![
    ArenaCloser::render_def(),
    Basic::render_def(),
    Twin::render_def(),
    Square::render_def(),
  ]
}
