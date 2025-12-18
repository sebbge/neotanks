use crate::world::stat_scale;
use crate::{Radius, Vec2};

use super::{Bullet, BulletData, BulletFactory, effect::Decay, movement::Projectile};

pub struct BasicBullet(pub Radius);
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
      vel: vel * stat_scale(speed, speed_stat, 1.0),
      radius: self.0,
      damage: stat_scale(damage, damage_stat, 3.0),
      penetration: stat_scale(penetration, penetration_stat, 1.0),
      color,
      lifetime: 2.0,
      age: 0.0,
    };
    Bullet::new(data, Projectile, Decay)
  }
}
