use engine::entity::bullet::module::*;

const BULLET_DRAG: f32 = 0.3;

#[derive(Default)]
pub struct Projectile;
impl BulletModule for Projectile {
  fn on_update(&mut self, bullet: &mut BulletData, dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
    bullet.base.pos += bullet.vel * dt;

    let drag = (1.0 - BULLET_DRAG * dt).max(0.0);
    bullet.vel *= drag;
    ModuleAction::Keep
  }
}

#[derive(Default)]
#[allow(dead_code)]
pub struct ProjectileNoDecay;
impl BulletModule for ProjectileNoDecay {
  fn on_update(&mut self, bullet: &mut BulletData, dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
    bullet.base.pos += bullet.vel * dt;

    ModuleAction::Keep
  }
}

#[derive(Default)]
#[allow(dead_code)]
pub struct Anchor;
impl BulletModule for Anchor {
  fn on_update(&mut self, bullet: &mut BulletData, _dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
    use engine::types::geo::Vec2;
    bullet.vel = Vec2::ZERO;
    ModuleAction::Keep
  }
}

#[derive(Default)]
#[allow(dead_code)]
pub struct Drone;
impl BulletModule for Drone {
  fn on_update(&mut self, bullet: &mut BulletData, dt: f32, i: &MouseInput, _bounds: &Rect) -> ModuleAction {
    bullet.age = 0.0;

    let desired_vel = (i.pos - bullet.base.pos) * 5.0;

    let speed_sq = desired_vel.length_squared();
    if speed_sq > bullet.max_speed * bullet.max_speed {
      bullet.vel = desired_vel.normalized() * bullet.max_speed;
    } else {
      bullet.vel = desired_vel;
    }

    bullet.base.pos += bullet.vel * dt;

    ModuleAction::Keep
  }
}
