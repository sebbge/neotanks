use super::base::Entity;
use crate::types::{Radius, Vec2, Xp};

#[non_exhaustive]
pub struct TankData {
  pub base: Entity,
  pub name: String,

  pub kind: u8,

  pub base_radius: Radius,
  pub base_fov: f32,
  pub fov: f32,

  pub xp: Xp,
  pub level: u8,
  pub stat_points: u8,
  pub stats: TankStats,
  pub kills: u32,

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

// TODO: gamerules
pub const MAX_LEVEL: u8 = 50;
pub const XP_PER_LEVEL: [u32; MAX_LEVEL as usize] = [
  0, 30, 91, 174, 276, 394, 527, 675, 836, 1009, 1194, 1391, 1599, 1817, 2046, 2285, 2533, 2792, 3059, 3335, 3621,
  3914, 4217, 4528, 4847, 5174, 5509, 5852, 6203, 6561, 6927, 7300, 7680, 8068, 8462, 8864, 9273, 9688, 10111, 10540,
  10975, 11418, 11866, 12322, 12783, 13251, 13726, 14206, 14693, 15186,
];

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

// behaviors
use super::base::behavior::{BehaviorAction, WasKilled};

pub trait Behavior: Send + Sync + 'static {
  fn on_update(&self, _base: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, _base: &mut TankData, _damage: f32) -> WasKilled {
    false
  }

  fn can_body_damage(&self, data: &TankData) -> bool {
    data.body_damage_cooldown <= 0.0
  }
}

pub trait CloneBehavior {
  fn boxed(&self) -> Box<dyn Behavior>;
}

impl<T: Behavior + Clone> CloneBehavior for T {
  fn boxed(&self) -> Box<dyn Behavior> {
    Box::new(self.clone())
  }
}
