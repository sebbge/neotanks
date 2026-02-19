use engine::entity::bullet::module::*;

const BULLET_DRAG: f32 = 0.1;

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
pub struct Penetration {
  pub stat_penetration: u8,
}
impl BulletModule for Penetration {
  fn on_create(&mut self, bullet: &mut BulletData) {
    bullet.base.max_health.set((1.5 * self.stat_penetration as f32 + 2.0) * bullet.max_health.base());
  }

  fn on_hit(&mut self, bullet: &mut BulletData, damage: f32) {
    if !bullet.is_dead() {
      bullet.take_damage(damage);
    }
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
    use engine::types::Vec2;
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
