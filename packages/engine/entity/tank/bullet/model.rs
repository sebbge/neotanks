use super::{
  Behavior, Bullet, BulletData, TankData,
  base::{Entity, Increaseable},
};
use crate::types::{
  Id, Mass,
  geo::{Angle, RPoly, Radians, Vec2},
};

pub struct BulletModel {
  pub id: fn() -> Id,
  pub mass: f32,
  pub bbox: RPoly,
  pub weak: bool,

  pub speed: f32,
  pub speed_salt: f32,
  pub health: f32,
  pub health_salt: f32,
  pub damage: f32,
  pub damage_salt: f32,

  pub behaviors: &'static [&'static dyn Behavior],
}
impl BulletModel {
  pub fn create(&self, tank: &TankData, pos: Vec2, vel: Vec2, angle: Angle<Radians>, vel_inherit_f: f32) -> Bullet {
    let mut speed = Increaseable::new(self.speed);
    speed.stat_increase(tank.stats.bullet_speed, self.speed_salt);

    let mut health = Increaseable::new(self.health);
    health.stat_increase(tank.stats.bullet_penetration, self.health_salt);

    let mut damage = Increaseable::new(self.damage);
    damage.stat_increase(tank.stats.bullet_damage, self.damage_salt);

    Bullet {
      data: BulletData {
        base: Entity {
          id: (self.id)(),
          pos,
          vel: vel * speed.actual() + tank.vel * vel_inherit_f,
          angle,
          mass: Mass::new(self.mass),
          color: tank.color,
          health: health.actual(),
          max_health: health,
          damage,
          bbox: self.bbox.clone(),
        },
        owner_id: tank.id,
        weak: self.weak,
        max_speed: speed.actual(),

        age: 0.0,
        max_age: Bullet::MAX_AGE,
        hit_lock: Bullet::HIT_TIMER,
        death_timer: Bullet::DEATH_TIMER,
      },
      behaviors: self.behaviors.to_vec(),
    }
  }
}
