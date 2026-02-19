use super::Entity;

pub trait EntityModule: Send + Sync {
  fn on_update(&mut self, _entity: &mut Entity, _dt: f32) -> ModuleAction {
    ModuleAction::Keep
  }
  fn on_hit(&mut self, _entity: &mut Entity, _damage: f32) {}
}

pub enum ModuleAction {
  Keep,
  Remove,
}
impl ModuleAction {
  #[inline]
  pub(crate) fn keep(self) -> bool {
    matches!(self, Self::Keep)
  }
}

// module plug-in helper
#[macro_export]
macro_rules! __mod {
  ($ty:ident { $($field:ident : $value:expr),* $(,)? }) => {
    || Box::new($ty { $($field : $value),* })
  };
  ($ty:ident ( $($arg:expr),* $(,)? )) => {
    || Box::new($ty( $($arg),* ))
  };
  ($ty:ident) => {
    || Box::new($ty::default())
  };
}
pub use crate::__mod as mod_;
