use super::tree::Evolution;
use crate::types::{Angle, IPoly, RPoly, Radians, Vec2};

#[non_exhaustive]
pub struct CannonDef {
  pub dist: Vec2,
  pub angle_offset: Angle<Radians>,
  pub bbox: IPoly,
  pub retract: f32,
  pub bullet_bbox: RPoly,
}

#[non_exhaustive]
pub struct TankDef {
  pub mid: u16,
  pub to: Vec<Evolution>,
  pub bbox: RPoly,
  pub cannons: Vec<CannonDef>,
}
