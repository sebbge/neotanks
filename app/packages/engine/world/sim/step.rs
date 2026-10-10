use crate::types::Rect;
use crate::world::rules::{Base, WorldRules, tree::EvolveTree};

use std::ops::Mul;
pub struct Step<'a> {
  pub rules: &'a WorldRules,
  pub bounds: &'a Rect,
  pub bases: &'a [Base],
  pub tree: &'a EvolveTree,
  pub dt: f32,
}
impl Step<'_> {
  const DEFAULT_TPS: f32 = 25.0;

  #[inline]
  pub fn per_s<T: Mul<f32, Output = T>>(&self, v: T) -> T {
    v * self.dt * Self::DEFAULT_TPS
  }

  #[inline]
  pub fn decay(&self, f: f32) -> f32 {
    f.powf(self.dt * Self::DEFAULT_TPS)
  }
}
