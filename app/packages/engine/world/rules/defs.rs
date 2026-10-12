use super::tree::Evolution;
use crate::entity::tank::factory::ClassDef;
use crate::types::{Angle, IPoly, RPoly, Radians, Vec2};

#[non_exhaustive]
pub struct PartDef {
  pub offset: Vec2,
  pub bbox: IPoly,
}

#[non_exhaustive]
pub struct CannonDef {
  pub dist: Vec2,
  pub angle_offset: Angle<Radians>,
  pub bbox: IPoly,
  pub parts: Vec<PartDef>,
  pub retract: f32,
  pub bullet_bbox: RPoly,
  pub turret: Option<u8>,
}

#[non_exhaustive]
pub struct TurretDef {
  pub offset: Vec2,
  pub radius: f32,
}

#[non_exhaustive]
pub struct TankDef {
  pub mid: u16,
  pub name: &'static str,
  pub class: Option<ClassDef>,
  pub tags: Vec<&'static str>,
  pub to: Vec<Evolution>,
  pub bbox: RPoly,
  pub cannons: Vec<CannonDef>,
  pub turrets: Vec<TurretDef>,
}
