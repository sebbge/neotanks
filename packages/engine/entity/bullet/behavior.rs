use super::{BulletData, base::behavior};
use crate::types::{Rect, Vec2};

pub trait Behavior: Send + Sync + 'static {
  fn on_update(&self, _bullet: &mut BulletData, _dt: f32, _ctx: &Context) -> behavior::Action {
    behavior::Action::Keep
  }

  fn on_hit(&self, bullet: &mut BulletData, damage: f32) {
    bullet.health -= damage;
  }
}

pub struct Context {
  pub cursor: Vec2,
  pub world_bounds: Rect,
}
