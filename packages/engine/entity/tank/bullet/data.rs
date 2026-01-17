use super::base::{Entity, behavior::BehaviorAction};
use crate::types::{
  Id,
  geo::{Rect, Vec2},
};

#[non_exhaustive]
pub struct BulletData {
  pub base: Entity,
  pub owner_id: Id,

  pub(crate) age: f32,
  pub(crate) max_age: f32,
  pub(crate) hit_lock: f32,
  pub(crate) death_timer: f32,
}

pub trait Behavior: Send + Sync {
  fn on_update(&self, _bullet: &mut BulletData, _dt: f32, _ctx: &Context) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_hit(&self, bullet: &mut BulletData, damage: f32) {
    bullet.health -= damage;
  }
}

pub struct Context {
  pub cursor: Vec2,
  pub world_bounds: Rect,
}
