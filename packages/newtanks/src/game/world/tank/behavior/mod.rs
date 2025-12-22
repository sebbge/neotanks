#![allow(unused)]
use super::{MAX_LEVEL, TankData, TankFov};

mod basic_damage;
pub use basic_damage::BasicDamage;
mod basic_movement;
pub use basic_movement::BasicMovement;
mod invincible;
pub use invincible::Invincible;

pub type WasKilled = bool;

pub enum BehaviorAction {
  Keep,
  Remove,
}

pub trait Behavior: Send + Sync {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, _data: &mut TankData, _damage: f32) -> WasKilled {
    false
  }

  fn can_body_damage(&self, data: &TankData) -> bool {
    data.body_damage_cooldown <= 0.0
  }
}
