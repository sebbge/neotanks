use crate::types::{Angle, Radians};
use std::collections::HashMap;

pub type Cache = HashMap<u32, Cached>;
#[derive(Default)]
pub struct Cached {
  pub tanks: HashMap<u32, CachedTank>,
  pub bullets: HashMap<u32, CachedBullet>,
  pub shapes: HashMap<u32, CachedShape>,
}

pub struct CachedTank {
  pub model: u16,
  pub x: f32,
  pub y: f32,
  pub i_angle: Angle<Radians>,
  pub health: f32,
  pub max_health: f32,
  pub fov: f32,
  pub recoils: Vec<f32>,
  pub level: u8,
  pub xp: u32,
  pub stat_points: u8,
  pub stats: Vec<(u8, u8, u8)>,

  pub color: u32,
  pub radius: f32,
  pub sides: u8,
}

pub struct CachedBullet {
  pub x: f32,
  pub y: f32,
  pub color: u32,
  pub radius: f32,
  pub sides: u8,
  pub owner_id: u32,
  //
  pub damage: f32,
}

pub struct CachedShape {
  pub x: f32,
  pub y: f32,
  pub angle: Angle<Radians>,
  pub health: f32,
  pub max_health: f32,
  pub color: u32,
  pub radius: f32,
  pub sides: u8,
  //
  pub xp: u32,
}
