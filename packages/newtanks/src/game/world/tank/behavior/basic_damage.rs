use super::{Behavior, BehaviorAction, TankData, WasKilled};

pub struct BasicDamage;
impl Behavior for BasicDamage {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, data: &mut TankData, damage: f32) -> WasKilled {
    if data.health <= 0.0 {
      return false;
    }

    if data.invulnerable_timer > 0.0 {
      return false;
    }

    data.health -= damage;
    data.health = data.health.max(0.0);
    data.regen_delay = 4.0;
    data.health <= 0.0
  }
}
