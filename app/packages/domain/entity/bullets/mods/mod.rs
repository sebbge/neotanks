use engine::meta::bullet_module::*;
// ============================= //

#[derive(Default)]
pub struct Projectile;
impl BulletModule for Projectile {
  fn on_update(&mut self, bullet: &mut BulletData, σ: &Step, _i: &MouseInput) -> ModuleAction {
    const BULLET_FRICTION: f32 = 0.9;

    bullet.vel_apply(σ);
    bullet.vel.scale(σ.decay(BULLET_FRICTION));

    let dir = bullet.base.vel.normalized();
    bullet.base.vel.offset(dir * σ.per_s(bullet.speed.actual() * 0.1));

    ModuleAction::Keep
  }
}

#[derive(Default)]
#[allow(dead_code)]
pub struct Anchor;
impl BulletModule for Anchor {
  fn on_update(&mut self, bullet: &mut BulletData, _σ: &Step, _i: &MouseInput) -> ModuleAction {
    use engine::types::Vec2;
    bullet.vel = Vec2::ZERO;
    ModuleAction::Keep
  }
}

#[derive(Default)]
#[allow(dead_code)]
pub struct Drone;
impl BulletModule for Drone {
  fn on_update(&mut self, bullet: &mut BulletData, σ: &Step, i: &MouseInput) -> ModuleAction {
    bullet.age = 0.0;

    let (dir, dist) = bullet.base.dir_dist_to(i.pos);
    bullet.base.vel.set(dir * (σ.damp(dist * 5.0)).min(bullet.speed.actual()));

    bullet.vel_apply(σ);

    ModuleAction::Keep
  }
}
