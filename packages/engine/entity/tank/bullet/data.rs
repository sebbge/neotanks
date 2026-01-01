use super::base::{Entity, behavior::BehaviorAction};
use crate::types::Id;

#[non_exhaustive]
pub struct BulletData {
  pub base: Entity,
  pub owner_id: Id,

  pub(crate) age: f32,
  pub(crate) max_age: f32,
}

pub trait Behavior: Send + Sync + 'static {
  fn on_update(&self, _bullet: &mut BulletData, _dt: f32, _ctx: &Context) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_hit(&self, bullet: &mut BulletData, damage: f32) {
    bullet.health -= damage;
  }
}

use crate::types::{Rect, Vec2};
pub struct Context {
  pub cursor: Vec2,
  pub world_bounds: Rect,
}
