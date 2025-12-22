use crate::game::world::stat_scale;
use crate::{Radius, Vec2};

use super::{Bullet, BulletData, BulletFactory, TankData, effect::Decay, movement::Projectile};

pub struct BasicBullet(pub Radius);
impl BulletFactory for BasicBullet {
  fn create(&self, tank_data: &TankData, pos: Vec2, vel: Vec2) -> Bullet {
    let speed = 300.0;
    let damage = 5.0;
    let penetration = 1.0;

    let data = BulletData {
      id: crate::bullet_id(),
      owner_id: tank_data.id,
      pos,
      vel: vel * stat_scale(speed, tank_data.stats.bullet_speed, 1.0),
      radius: self.0,
      damage: stat_scale(damage, tank_data.stats.bullet_damage, 3.0),
      penetration: stat_scale(penetration, tank_data.stats.bullet_penetration, 1.0),
      color: tank_data.color,
      lifetime: 2.0,
      age: 0.0,
    };
    Bullet::new(data, Projectile, Decay)
  }
}
