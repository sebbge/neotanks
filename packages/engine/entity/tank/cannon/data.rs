use super::{BulletModel, base::Increaseable};
use crate::types::{Angle, Vec2};

pub struct Mount {
  pub dir: Vec2,
  pub dist: Vec2,
  pub angle_offset: Angle,

  // visual: relative to tank radius
  pub barrel_length_f: f32,
  pub barrel_width_f: f32,
}

pub struct Barrel {
  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub vel_inherit_f: f32,

  pub cadence: Increaseable<f32>, // reload time (s)
  pub cooldown: f32,              // (s)
}
