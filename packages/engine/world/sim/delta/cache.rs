use crate::types::Id;
use std::collections::HashMap;

pub type Cache = HashMap<Id, View>;
#[derive(Default)]
pub struct View {
  pub tanks: HashMap<Id, Tank>,
  pub bullets: HashMap<Id, Bullet>,
  pub shapes: HashMap<Id, Shape>,
}

#[derive(Clone, Copy)]
pub struct Tank {
  pub x: f32,
  pub y: f32,
  pub angle: f32,
  pub health: f32,
  pub max_health: f32,
  pub fov: f32,
  pub recoil: f32,
  pub level: u8,
  pub xp: u32,
  pub stat_points: u8,
  pub kind: u8,
  pub color: u32,
  pub radius: f32,
  pub sides: u8,
}

#[derive(Clone, Copy)]
pub struct Bullet {
  pub x: f32,
  pub y: f32,
  pub angle: f32,
  pub color: u32,
  pub radius: f32,
  pub sides: u8,
  pub owner_id: Id,
}

#[derive(Clone, Copy)]
pub struct Shape {
  pub x: f32,
  pub y: f32,
  pub angle: f32,
  pub health: f32,
  pub max_health: f32,
  pub color: u32,
  pub radius: f32,
  pub sides: u8,
}
