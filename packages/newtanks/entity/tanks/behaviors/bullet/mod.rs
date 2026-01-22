use engine::{
  entity::{
    base::behavior,
    bullet::{Behavior, BulletContext, BulletData},
  },
  types::geo::Vec2,
};

const BULLET_DRAG: f32 = 0.3;

pub struct Projectile;
impl Behavior for Projectile {
  fn on_update(&self, bullet: &mut BulletData, dt: f32, _: &BulletContext) -> behavior::BehaviorAction {
    bullet.base.pos += bullet.vel * dt;

    let drag = (1.0 - BULLET_DRAG * dt).max(0.0);
    bullet.vel *= drag;
    behavior::BehaviorAction::Keep
  }
}

pub struct ProjectileNoDecay;
impl Behavior for ProjectileNoDecay {
  fn on_update(&self, bullet: &mut BulletData, dt: f32, _: &BulletContext) -> behavior::BehaviorAction {
    bullet.base.pos += bullet.vel * dt;

    behavior::BehaviorAction::Keep
  }
}

pub struct Anchor;
impl Behavior for Anchor {
  fn on_update(&self, bullet: &mut BulletData, _dt: f32, _ctx: &BulletContext) -> behavior::BehaviorAction {
    bullet.vel = Vec2::ZERO;
    behavior::BehaviorAction::Keep
  }
}

pub struct Drone;
impl Behavior for Drone {
  fn on_update(&self, bullet: &mut BulletData, dt: f32, ctx: &BulletContext) -> behavior::BehaviorAction {
    bullet.age = 0.0;

    let desired_vel = (ctx.i_mouse.pos - bullet.base.pos) * 5.0;

    let speed_sq = desired_vel.length_squared();
    if speed_sq > bullet.max_speed * bullet.max_speed {
      bullet.vel = desired_vel.normalized() * bullet.max_speed;
    } else {
      bullet.vel = desired_vel;
    }

    bullet.base.pos += bullet.vel * dt;

    behavior::BehaviorAction::Keep
  }
}
