pub mod factory;
pub mod module;

use super::base;
mod physics;

use module::BulletModule;
#[non_exhaustive]
pub struct Bullet {
  pub(crate) data: BulletData,
  modules: Vec<Box<dyn BulletModule>>,
}
impl Bullet {
  pub const MAX_AGE: f32 = 3.0;
  pub const HIT_TIMER: f32 = 0.075;
  pub const DEATH_TIMER: f32 = 0.05;

  pub fn add_module(&mut self, m: fn() -> Box<dyn BulletModule>) {
    self.modules.push(m());
  }
}

use crate::types::Id;
#[non_exhaustive]
pub struct BulletData {
  pub base: base::Entity,
  pub owner_id: Id,
  pub weak: bool,
  pub max_speed: f32,

  pub age: f32,
  pub(crate) max_age: f32,

  pub(crate) t_hit: f32,
  pub(crate) t_death: f32,
}
