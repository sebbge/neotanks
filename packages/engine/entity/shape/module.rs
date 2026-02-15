pub use super::ShapeData;
pub use super::base::module::{EntityModule, ModuleAction};
pub use crate::types::geo::Rect;

pub trait ShapeModule: Send + Sync {
  fn on_update(&mut self, _shape: &mut ShapeData, _dt: f32, _bounds: &Rect) -> ModuleAction {
    ModuleAction::Keep
  }
  fn on_hit(&mut self, _shape: &mut ShapeData, _damage: f32) {}
}

impl<T: EntityModule> ShapeModule for T {
  fn on_update(&mut self, shape: &mut ShapeData, dt: f32, _bounds: &Rect) -> ModuleAction {
    (*self).on_update(&mut shape.base, dt)
  }
  fn on_hit(&mut self, shape: &mut ShapeData, damage: f32) {
    (*self).on_hit(&mut shape.base, damage);
  }
}
