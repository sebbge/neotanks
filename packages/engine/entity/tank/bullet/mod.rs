use super::{TankData, base};
mod model;
pub use model::BulletModel;
mod physics;
pub use physics::BulletContext;

use crate::types::Id;

#[non_exhaustive]
pub struct Bullet {
  pub(crate) data: BulletData,
  behaviors: Vec<&'static dyn Behavior>,
}
impl Bullet {
  pub const MAX_AGE: f32 = 3.0;
  pub const HIT_TIMER: f32 = 0.075;
  pub const DEATH_TIMER: f32 = 0.05;

  pub fn add_behavior(&mut self, b: &'static dyn Behavior) {
    self.behaviors.push(b);
  }
}

#[non_exhaustive]
pub struct BulletData {
  pub base: base::Entity,
  pub owner_id: Id,
  pub weak: bool,
  pub max_speed: f32,

  pub age: f32,
  pub(crate) max_age: f32,
  pub(crate) hit_lock: f32,
  pub(crate) death_timer: f32,
}

use base::behavior::BehaviorAction;
pub trait Behavior: Send + Sync {
  fn on_update(&self, _bullet: &mut BulletData, _dt: f32, _ctx: &BulletContext) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_hit(&self, bullet: &mut BulletData, damage: f32) {
    bullet.health -= damage;
  }
}
