pub mod defs;
pub mod tree;

mod leaders;
pub use leaders::{LeaderEntry, Leaderboard};

mod mode;
pub use mode::*;

pub struct WorldRules {
  pub max_players: u32,
  pub max_shapes: usize,
  pub leaderboard_size: usize,
  pub levels: &'static [u32],
  pub stat_points_full_until: u8,
  pub stat_points_every: u8,
  pub shape_xp_multiplier: f32,
  pub kill_xp_share: f32,
  pub kill_xp_full_from: u8,
  pub spawn_protection: f32,
  pub regen_delay: f32,
  pub growth_per_level: f32,
  pub slowdown_per_level: f32,
  pub slowdown_until_level: u8,
  pub own_bullet_collision: bool,
  pub posthumous_bullets: bool,
  pub base_damage: f32,
  pub base_push: f32,
  pub bullet_tank_damage: f32,
  pub leader_arrow: bool,
  pub respawn_curve: f32,
}
impl WorldRules {
  pub fn respawn_xp(&self, xp: u32) -> u32 {
    (xp as f32).powf(self.respawn_curve) as u32
  }

  pub fn max_level(&self) -> u8 {
    self.levels.len().clamp(1, u8::MAX as usize) as u8
  }

  pub fn level_for(&self, xp: u32) -> u8 {
    (self.levels.partition_point(|&t| t <= xp) as u8).clamp(1, self.max_level())
  }

  pub fn growth(&self, level: u8) -> f32 {
    (1.0 + self.growth_per_level).powi(level.max(1) as i32 - 1)
  }

  pub fn slowdown(&self, level: u8) -> f32 {
    let levels = level.clamp(1, self.slowdown_until_level.max(1)) - 1;
    (1.0 + self.slowdown_per_level).powi(levels as i32)
  }

  pub fn stat_points(&self, level: u8) -> u8 {
    let full = level.min(self.stat_points_full_until).saturating_sub(1);
    let extra = level.saturating_sub(self.stat_points_full_until) / self.stat_points_every.max(1);
    full + extra
  }

  pub fn shape_xp(&self, xp: u32) -> u32 {
    (xp as f32 * self.shape_xp_multiplier).round() as u32
  }

  pub fn kill_xp(&self, victim_xp: u32, killer_level: u8) -> u32 {
    let share = if killer_level >= self.kill_xp_full_from { 1.0 } else { self.kill_xp_share };
    (victim_xp as f32 * share).round() as u32
  }
}
