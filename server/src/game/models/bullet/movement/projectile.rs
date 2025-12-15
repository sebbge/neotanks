use super::BulletMovement;
use super::{BULLET_DRAG, BulletContext, BulletData};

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
