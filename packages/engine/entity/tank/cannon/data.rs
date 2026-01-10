use super::BulletModel;
use crate::types::geo::{Angle, IPoly, Radians, Vec2};

pub struct Mount {
  pub dir: Vec2,
  pub dist: Vec2,
  pub angle_offset: Angle<Radians>,

  pub bbox: IPoly,
}

pub struct Barrel {
  pub secondary: bool,
  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub vel_inherit_f: f32,
}
