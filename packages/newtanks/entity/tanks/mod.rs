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

use engine::{
  entity::{
    bullet::BulletModel,
    tank::{Tank, TankFactory, TankModel, cannon::CannonModel},
  },
  types::{
    Id, ModelId,
    geo::{Angle, IPoly, RPoly, Vec2},
  },
};
//
mod basic;
mod cell;
mod twin;
// dev
mod ac;
mod square;
pub(super) use {ac::ArenaCloser, basic::Basic, cell::Cell, square::Square, twin::Twin};
