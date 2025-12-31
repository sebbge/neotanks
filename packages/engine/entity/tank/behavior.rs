use super::{TankData, base::behavior};

pub trait Behavior: Send + Sync + 'static {
  fn on_update(&self, _base: &mut TankData, _dt: f32) -> behavior::Action {
    behavior::Action::Keep
  }

  fn on_damage(&self, _base: &mut TankData, _damage: f32) -> behavior::WasKilled {
    false
  }

  fn can_body_damage(&self, data: &TankData) -> bool {
    data.body_damage_cooldown <= 0.0
  }
}
