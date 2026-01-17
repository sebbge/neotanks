use engine::{
  entity::{
    base::behavior,
    bullet::{Behavior, BulletData, Context},
  },
  types::geo::Vec2,
};

const BULLET_DRAG: f32 = 0.3;

pub struct Projectile;
impl Behavior for Projectile {
  fn on_update(&self, bullet: &mut BulletData, dt: f32, _: &Context) -> behavior::BehaviorAction {
    let base = &mut bullet.base;
    base.pos += base.vel * dt;

    let drag = (1.0 - BULLET_DRAG * dt).max(0.0);
    bullet.vel *= drag;
    behavior::BehaviorAction::Keep
  }
}

pub struct ProjectileNoDecay;
impl Behavior for ProjectileNoDecay {
  fn on_update(&self, bullet: &mut BulletData, dt: f32, _: &Context) -> behavior::BehaviorAction {
    let base = &mut bullet.base;
    base.pos += base.vel * dt;

    behavior::BehaviorAction::Keep
  }
}

pub struct Anchor;
impl Behavior for Anchor {
  fn on_update(&self, bullet: &mut BulletData, _dt: f32, _ctx: &Context) -> behavior::BehaviorAction {
    bullet.vel = Vec2::ZERO;
    behavior::BehaviorAction::Keep
  }
}

pub struct Drone;
impl Behavior for Drone {
  fn on_update(&self, bullet: &mut BulletData, dt: f32, ctx: &Context) -> behavior::BehaviorAction {
    let to_target = ctx.cursor - bullet.pos;
    let steer = 8.0;

    bullet.vel += to_target * steer * dt;

    let base = &mut bullet.base;
    base.pos += base.vel * dt;
    behavior::BehaviorAction::Keep
  }
}
