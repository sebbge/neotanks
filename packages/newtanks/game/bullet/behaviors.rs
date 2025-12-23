use engine::{
  entity::bullet::{BulletContext, BulletData, BulletEffect, BulletMovement},
  types::Vec2,
};

const BULLET_DRAG: f32 = 0.4;

pub struct Decay;
impl BulletEffect for Decay {
  fn on_hit(&self, bullet: &mut BulletData, absorbed: f32) {
    bullet.health -= absorbed;
  }
}

pub struct Projectile;
impl BulletMovement for Projectile {
  fn update(&self, bullet: &mut BulletData, dt: f32, _: &BulletContext) {
    let base = &mut bullet.base;
    base.pos += base.vel * dt;

    bullet.health -= dt;

    let drag = (1.0 - BULLET_DRAG * dt).max(0.0);
    bullet.vel *= drag;
  }
}

#[allow(unused)]
pub struct Anchor;
impl BulletMovement for Anchor {
  fn update(&self, bullet: &mut BulletData, _dt: f32, _ctx: &BulletContext) {
    bullet.vel = Vec2::ZERO;
  }
}

#[allow(unused)]
pub struct Drone;
impl BulletMovement for Drone {
  fn update(&self, bullet: &mut BulletData, dt: f32, ctx: &BulletContext) {
    let to_target = ctx.cursor - bullet.pos;
    let steer = 8.0;

    bullet.vel += to_target * steer * dt;

    let base = &mut bullet.base;
    base.pos += base.vel * dt;
  }
}
