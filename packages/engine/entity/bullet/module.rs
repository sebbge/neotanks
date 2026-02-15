pub use super::BulletData;
pub use super::base::module::{EntityModule, ModuleAction};
pub use crate::types::{MouseInput, geo::Rect};

pub trait BulletModule: Send + Sync {
  fn on_update(&mut self, _bullet: &mut BulletData, _dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
    ModuleAction::Keep
  }
  fn on_hit(&mut self, _bullet: &mut BulletData, _damage: f32) {}
}

impl<T: EntityModule> BulletModule for T {
  fn on_update(&mut self, bullet: &mut BulletData, dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
    self.on_update(&mut bullet.base, dt)
  }
  fn on_hit(&mut self, bullet: &mut BulletData, damage: f32) {
    self.on_hit(&mut bullet.base, damage);
  }
}
