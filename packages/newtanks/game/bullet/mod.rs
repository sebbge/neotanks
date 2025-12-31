#![allow(unused)]
use engine::{
  entity::{
    base::{BoundingBox, Entity, Increaseable},
    bullet::{Bullet, BulletData, BulletFactory},
    tank::TankData,
  },
  types::{InvMass, Radius, Vec2},
};

mod behaviors;

pub struct BasicBullet {
  pub radius: Radius,
  pub speed: f32,
  pub health: f32,
  pub damage: f32,
}
impl BulletFactory for BasicBullet {
  fn create(&self, tank: &TankData, pos: Vec2, vel: Vec2) -> Bullet {
    let mut speed = Increaseable::new(self.speed);
    speed.stat_increase(tank.stats.bullet_speed, 1.0);

    let mut health = Increaseable::new(self.health);
    health.stat_increase(tank.stats.bullet_penetration, 2.0);

    let mut damage = Increaseable::new(self.damage);
    damage.stat_increase(tank.stats.bullet_damage, 3.0);

    let base = Entity {
      id: crate::bullet_id(),
      pos,
      vel: vel * speed.actual(),
      angle: 0.0,
      mass: InvMass::new(1.0),
      color: tank.color,
      health: health.actual(),
      max_health: health,
      damage,
      bbox: BoundingBox::circle(self.radius),
    };

    let data = BulletData::new(base, tank.id);

    let mut bullet = Bullet::new(data);
    bullet.add_behavior(behaviors::Projectile);

    bullet
  }
}
