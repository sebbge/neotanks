use super::{BulletContext, BulletData, BulletMovement};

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
