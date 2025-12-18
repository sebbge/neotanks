use super::{BulletContext, BulletData};
use crate::Vec2;

const BULLET_DRAG: f32 = 0.4;

pub trait BulletMovement: Send + Sync {
  fn update(&self, bullet: &mut BulletData, dt: f32, ctx: &BulletContext);
}

pub struct Projectile;
impl BulletMovement for Projectile {
  fn update(&self, bullet: &mut BulletData, dt: f32, _: &BulletContext) {
    bullet.pos += bullet.vel * dt;
    bullet.lifetime -= dt;
    bullet.age += dt;

    let drag = (1.0 - BULLET_DRAG * dt).max(0.0);
    bullet.vel *= drag;
  }
}

#[allow(unused)]
pub struct Anchor;
impl BulletMovement for Anchor {
  fn update(&self, bullet: &mut BulletData, dt: f32, _ctx: &BulletContext) {
    bullet.vel = Vec2::ZERO;
    bullet.age += dt;
  }
}

#[allow(unused)]
pub struct Drone;
impl BulletMovement for Drone {
  fn update(&self, bullet: &mut BulletData, dt: f32, ctx: &BulletContext) {
    let dir = (ctx.cursor - bullet.pos).normalized();
    let speed = bullet.vel.length();

    bullet.vel = dir * speed;
    bullet.pos += bullet.vel * dt;
    bullet.age += dt;
  }
}
