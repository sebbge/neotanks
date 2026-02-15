pub use super::TankData;
pub use super::base::module::{EntityModule, ModuleAction};
pub use crate::types::Xp;

pub type ModuleSet = &'static [fn() -> Box<dyn TankModule>];

pub trait TankModule: Send + Sync {
  fn on_update(&mut self, _base: &mut TankData, _dt: f32) -> ModuleAction {
    ModuleAction::Keep
  }
  fn on_hit(&mut self, _base: &mut TankData, _damage: f32) {}
  fn on_gain_xp(&self, _base: &mut TankData, _xp: Xp) {}
}

impl<T: EntityModule> TankModule for T {
  fn on_update(&mut self, base: &mut TankData, dt: f32) -> ModuleAction {
    self.on_update(&mut base.base, dt)
  }
  fn on_hit(&mut self, base: &mut TankData, damage: f32) {
    self.on_hit(&mut base.base, damage);
  }
}
