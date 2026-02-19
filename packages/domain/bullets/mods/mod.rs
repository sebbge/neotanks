use engine::meta::bullet_module::*;
// ============================= //

#[derive(Default)]
pub struct Projectile;
impl BulletModule for Projectile {
  fn on_update(&mut self, bullet: &mut BulletData, dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
    const BULLET_FRICTION: f32 = 0.1;

    bullet.vel_apply(dt);
    bullet.vel.scale(1.0 / (1.0 + BULLET_FRICTION * dt));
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
    bullet.vel_apply(dt);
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

    let (dir, dist) = bullet.base.dir_dist_to(i.pos);
    bullet.base.vel.set(dir * (dist * 5.0).min(bullet.max_speed));

    bullet.vel_apply(dt);

    ModuleAction::Keep
  }
}
