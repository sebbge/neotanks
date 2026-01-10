use crate::types::{
  Id,
  geo::{Angle, Radians},
};
use std::collections::HashMap;

pub type Cache = HashMap<Id, Cached>;
#[derive(Default)]
pub struct Cached {
  pub tanks: HashMap<Id, CachedTank>,
  pub bullets: HashMap<Id, CachedBullet>,
  pub shapes: HashMap<Id, CachedShape>,
}

pub struct CachedTank {
  pub model: u16,
  pub x: f32,
  pub y: f32,
  pub angle: Angle<Radians>,
  pub health: f32,
  pub max_health: f32,
  pub fov: f32,
  pub recoils: Vec<f32>,
  pub level: u8,
  pub xp: u32,
  pub stat_points: u8,

  pub color: u32,
  pub radius: f32,
  pub sides: u8,
}

pub struct CachedBullet {
  pub x: f32,
  pub y: f32,
  pub angle: Angle<Radians>,
  pub color: u32,
  pub radius: f32,
  pub sides: u8,
  pub owner_id: Id,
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
}
