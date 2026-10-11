use super::{CollideWith, Entity, Physics};
use crate::world::sim::Step;

pub trait EntityModule: Send + Sync {
  fn on_update(&mut self, _entity: &mut Entity, _σ: &Step) -> ModuleAction {
    ModuleAction::Keep
  }
  fn on_hit(&mut self, _entity: &mut Entity, _damage: f32) {}
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Contact {
  Hit,
  Push,
  Pass,
}

impl Contact {
  pub(crate) fn settle<A: CollideWith<B>, B: Physics>(self, a: &mut A, b: &mut B) -> bool {
    match self {
      Self::Hit => true,
      Self::Push => {
        a.separate(b);
        false
      }
      Self::Pass => false,
    }
  }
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
  ($ty:ident :: $ctor:ident ( $($arg:expr),* $(,)? )) => {
    || Box::new($ty::$ctor( $($arg),* ))
  };
  ($ty:ident) => {
    || Box::new($ty::default())
  };
}
pub use crate::__mod as mod_;
