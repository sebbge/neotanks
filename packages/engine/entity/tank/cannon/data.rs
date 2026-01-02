use super::BulletModel;
use crate::entity::base::IPoly;
use crate::types::{Angle, Radians, Vec2};

pub struct Mount {
  pub dir: Vec2,
  pub dist: Vec2,
  pub angle_offset: Angle<Radians>,

  pub bbox: IPoly,
  // relative to tank radius
  // pub barrel_length_f: f32, // %
  // pub barrel_width_f: f32,  // %
}

pub struct Barrel {
  pub secondary: bool,
  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub vel_inherit_f: f32, // %
}
