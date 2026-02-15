pub mod factory;
pub mod module;

use super::base;
mod physics;

pub mod cannon;

use crate::types::geo::{Angle, Radians, Vec2};

use super::bullet::Bullet;
use module::TankModule;
#[non_exhaustive]
pub struct Tank {
  pub(crate) data: TankData,
  modules: Vec<Box<dyn TankModule>>,
  pub(crate) cannons: Vec<cannon::Cannon>,
}
impl Tank {
  const HIT_TIMER: f32 = 0.04;

  pub(crate) fn shoot(&mut self, bid: &crate::world::EntityId) -> Vec<Bullet> {
    if !self.data.i_mouse.left {
      return Vec::new();
    }

    self.data.cadence.stat_reduce(self.stats.reload, 1.5);
    let cadence = self.cadence.actual();
    if cadence <= 0.0 {
      return Vec::new();
    }

    if self.cooldown1 <= 0.0 {
      self.cooldown1 = cadence;
      self.shot_mask = 0;
    }

    let secondary = self.cooldown1 <= cadence / 2.0;
    let mask = if secondary { 0b10 } else { 0b01 };

    if (self.shot_mask & mask) != 0 {
      return Vec::new();
    }

    let mut bullets = Vec::new();
    for c in self.cannons.iter_mut().filter(|c| c.barrel.secondary == secondary) {
      bullets.extend(c.try_fire(&mut self.data, bid));
    }

    if !bullets.is_empty() {
      self.shot_mask |= mask;
    }

    bullets
  }

  pub(crate) fn input(&mut self, new_dir: Vec2, t_angle: Angle<Radians>, mouse: crate::types::MouseInput) {
    self.i_dir = new_dir.normalized();
    self.i_angle = t_angle;
    self.i_mouse = mouse;
  }

  pub fn xp(&mut self, amount: crate::types::Xp) {
    self.xp += amount;
    for b in &self.modules {
      b.on_gain_xp(&mut self.data, amount);
    }
  }

  #[inline]
  pub fn cannons(&self) -> &[cannon::Cannon] {
    &self.cannons
  }
}
impl Tank {
  pub fn add_module(&mut self, m: fn() -> Box<dyn TankModule>) {
    self.modules.push(m());
  }
}

// data

use super::base::Entity;
use crate::types::{Incr, ModelId, MouseInput, Radius, Xp};

#[non_exhaustive]
pub struct TankData {
  pub base: Entity,
  pub name: String,
  pub mid: ModelId,

  pub base_radius: Radius,
  pub fov: Incr<f32>,

  pub max_speed: Incr<f32>,
  pub acceleration: Incr<f32>,
  pub regen_speed: Incr<f32>,

  pub xp: Xp,
  pub level: u8,
  pub stat_points: u8,
  pub stats: TankStats,
  pub kills: u32,

  // cannons
  pub cadence: Incr<f32>, // reload time (s)
  pub cooldown1: f32,     // (s) time remaining in current firing cycle
  pub shot_mask: u8,      // bit0: primary half fired, bit1: secondary half fired

  // user input
  pub i_dir: Vec2,
  pub i_angle: Angle<Radians>,
  pub i_mouse: MouseInput,

  // timers
  pub t_shoot: f32,
  pub t_invulnerable: f32,
  pub t_hit: f32,
}
impl TankData {
  pub(crate) fn upgrade_stat(&mut self, stat_index: u8) -> bool {
    if self.stat_points == 0 {
      return false;
    }

    let stat = match stat_index {
      // 0 => &mut self.stats.health_regen,
      1 => &mut self.stats.max_health,
      2 => &mut self.stats.body_damage,
      3 => &mut self.stats.bullet_speed,
      4 => &mut self.stats.bullet_penetration,
      5 => &mut self.stats.bullet_damage,
      6 => &mut self.stats.reload,
      7 => &mut self.stats.movement_speed,
      _ => return false,
    };

    if *stat >= 7 {
      return false;
    }

    *stat += 1;
    self.stat_points -= 1;
    true
  }
}

// TODO: gamerules
pub const MAX_LEVEL: u8 = 50;
pub const XP_PER_LEVEL: [u32; MAX_LEVEL as usize] = [
  0, 30, 91, 174, 276, 394, 527, 675, 836, 1009, 1194, 1391, 1599, 1817, 2046, 2285, 2533, 2792, 3059, 3335, 3621,
  3914, 4217, 4528, 4847, 5174, 5509, 5852, 6203, 6561, 6927, 7300, 7680, 8068, 8462, 8864, 9273, 9688, 10111, 10540,
  10975, 11418, 11866, 12322, 12783, 13251, 13726, 14206, 14693, 15186,
];

#[derive(Default, Clone, Copy)]
pub struct TankStats {
  // pub health_regen: u8,
  pub max_health: u8,
  pub body_damage: u8,
  pub bullet_speed: u8,
  pub bullet_penetration: u8,
  pub bullet_damage: u8,
  pub reload: u8,
  pub movement_speed: u8,
}

pub struct Evolution {
  pub mid: ModelId,
  pub level: u32,
}

use crate::types::geo::RPoly;
use cannon::CannonRenDef;
pub struct TankRenDef {
  pub mid: ModelId,
  pub to: Vec<Evolution>,
  pub bbox: RPoly,
  pub cannons: Vec<CannonRenDef>,
}
