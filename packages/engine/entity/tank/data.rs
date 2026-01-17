use super::base::{Entity, Increaseable};
use crate::types::{
  ModelId, Radius, Xp,
  geo::{Angle, Radians, Vec2},
};

#[non_exhaustive]
pub struct TankData {
  pub base: Entity,
  pub name: String,
  pub mid: ModelId,

  pub base_radius: Radius,
  pub fov: Increaseable<f32>,

  pub max_speed: Increaseable<f32>,
  pub acceleration: Increaseable<f32>,
  pub regen_speed: Increaseable<f32>,

  pub xp: Xp,
  pub level: u8,
  pub stat_points: u8,
  pub stats: TankStats,
  pub kills: u32,

  // cannons
  pub cadence: Increaseable<f32>, // reload time (s)
  pub cooldown1: f32,             // (s) time remaining in current firing cycle
  pub shot_mask: u8,              // bit0: primary half fired, bit1: secondary half fired

  // user input
  pub i_dir: Vec2,
  pub i_angle: Angle<Radians>,
  pub i_shooting: bool,

  // timers
  pub t_regen: f32,
  pub t_shoot: f32,
  pub t_invulnerable: f32,
  pub t_damage: f32,
}
impl TankData {
  pub(crate) fn add_xp(&mut self, xp: Xp) {
    self.xp += xp;
  }

  pub(crate) fn apply_damage_cooldown(&mut self) {
    self.t_damage = 0.1;
  }

  pub(crate) fn upgrade_stat(&mut self, stat_index: u8) -> bool {
    if self.stat_points == 0 {
      return false;
    }

    let stat = match stat_index {
      0 => &mut self.stats.health_regen,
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

#[derive(Default, Clone)]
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

use super::base::behavior::{BehaviorAction, WasKilled};
pub trait Behavior: Send + Sync {
  fn on_update(&self, _base: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, _base: &mut TankData, _damage: f32) -> WasKilled {
    false
  }

  fn on_gain_xp(&self, _base: &mut TankData, _xp: Xp) {}

  fn can_body_damage(&self, data: &TankData) -> bool {
    data.t_damage <= 0.0
  }
}
