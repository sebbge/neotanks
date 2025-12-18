use super::TankData;

mod basic_damage;
pub use basic_damage::BasicDamage;
mod basic_movement;
pub use basic_movement::BasicMovement;
mod invincible;
pub use invincible::Invincible;

pub enum BehaviorAction {
  Keep,
  Remove,
}

pub trait Behavior: Send {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, _data: &mut TankData, _damage: f32) -> bool {
    false
  }
}
