use super::{Behavior, BehaviorAction, TankData, WasKilled};

pub struct Invincible;
impl Behavior for Invincible {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, _data: &mut TankData, _damage: f32) -> WasKilled {
    false
  }

  fn can_body_damage(&self, data: &TankData) -> bool {
    false
  }
}
