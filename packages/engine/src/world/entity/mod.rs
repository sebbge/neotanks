use crate::Vec2;

pub mod base;

use base::EntityBase;

pub struct Shape {
  pub base: EntityBase,

  pub name: String,
  pub xp: u32,

  pub spin_speed: f32,
  pub drift_angle: f32,
  pub drift_timer: f32,
}
pub struct BulletData {
  pub base: EntityBase,

  pub owner_id: u32,
}

#[derive(Default)]
pub struct TankStats {
  pub health_regen: u8,
  pub max_health: u8,
  pub body_damage: u8,
  pub bullet_speed: u8,
  pub bullet_penetration: u8,
  pub bullet_damage: u8,
  pub reload: u8,
  pub movement_speed: u8,
}

pub struct TankData {
  pub base: EntityBase,

  pub name: String,
  pub base_fov: f32,
  pub fov: f32,
  pub xp: u32,
  pub kills: u32,

  pub stat_points: u8,
  pub stats: TankStats,

  // input
  pub input: Vec2,
  pub target_angle: f32,
  pub shooting: bool,

  // timers
  pub regen_delay: f32,
  pub shoot_cooldown: f32,
  pub invulnerable_timer: f32,
  pub body_damage_cooldown: f32,
}
