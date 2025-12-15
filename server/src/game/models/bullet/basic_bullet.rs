use super::{Bullet, BulletData, BulletFactory, stat_scale};
use crate::game::Vec2;

use super::effect::Decay;
use super::movement::Projectile;

pub struct BasicBullet(pub f32);
impl BulletFactory for BasicBullet {
  fn create(
    &self,
    owner_id: u32,
    pos: Vec2,
    vel: Vec2,
    color: u32,
    speed_stat: u8,
    damage_stat: u8,
    penetration_stat: u8,
  ) -> Bullet {
    let speed = 300.0;
    let damage = 5.0;
    let penetration = 1.0;

    let data = BulletData {
      id: crate::bullet_id(),
      owner_id,
      pos,
      vel: vel * stat_scale(speed, speed_stat),
      radius: self.0,
      damage: stat_scale(damage, damage_stat),
      penetration: stat_scale(penetration, penetration_stat),
      color,
      lifetime: 2.0,
      age: 0.0,
    };
    Bullet::new(data, Projectile, Decay)
  }
}
