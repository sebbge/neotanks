use super::base::Entity;
use super::{Bullet, BulletData, BulletModule};
use crate::entity::tank::TankData;
use crate::types::{
  Id, Incr, Mass,
  geo::{Angle, Radians, Vec2},
};

pub use crate::entity::base::module::mod_;
pub use crate::types::geo::{IPoly, RPoly};
pub struct BulletModel {
  pub mass: f32,
  pub bbox: RPoly,
  pub weak: bool,

  pub speed: f32,
  pub speed_f: f32,
  pub health: f32,
  pub health_f: f32,
  pub damage: f32,
  pub damage_f: f32,

  pub modules: &'static [fn() -> Box<dyn BulletModule>],
}
impl BulletModel {
  pub fn create(
    &self,
    tank: &TankData,
    id: Id,
    pos: Vec2,
    vel: Vec2,
    angle: Angle<Radians>,
    vel_inherit_f: f32,
  ) -> Bullet {
    let mut speed = Incr::new(self.speed);
    speed.stat_increase(tank.stats.bullet_speed, self.speed_f);

    let mut health = Incr::new(self.health);
    health.stat_increase(tank.stats.bullet_penetration, self.health_f);

    let mut damage = Incr::new(self.damage);
    damage.stat_increase(tank.stats.bullet_damage, self.damage_f);

    Bullet {
      data: BulletData {
        base: Entity {
          id,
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
        t_hit: Bullet::HIT_TIMER,
        t_death: Bullet::DEATH_TIMER,
      },
      modules: self.modules.iter().map(|m| m()).collect(),
    }
  }
}
