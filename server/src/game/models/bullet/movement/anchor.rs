use super::{BulletContext, BulletData, BulletMovement};
use crate::game::Vec2;

pub struct Anchor;
impl BulletMovement for Anchor {
  fn update(&self, bullet: &mut BulletData, dt: f32, _ctx: &BulletContext) {
    bullet.vel = Vec2::ZERO;
    bullet.age += dt;
  }
}
