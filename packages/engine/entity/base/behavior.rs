pub type WasKilled = bool;
pub type StillAlive = bool;

pub enum BehaviorAction {
  Keep,
  Remove,
}
impl BehaviorAction {
  #[inline]
  pub(crate) fn keep(self) -> bool {
    matches!(self, Self::Keep)
  }
}
