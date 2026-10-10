use super::{Bullet, BulletData, BulletModule};
use crate::entity::{
  Entity,
  tank::{TankData, cannon::Cannon},
};
use crate::types::{Incr, RPoly, Vec2};

pub struct BulletModel {
  pub bbox: RPoly,
  pub health: f32,
  pub speed: f32,
  pub damage: f32,
  pub lifetime: f32,
  pub absorb: f32,
  pub weak: bool,
  pub modules: &'static [fn() -> Box<dyn BulletModule>],
}
impl BulletModel {
  pub fn create(&self, tank: &TankData, cannon: &Cannon, id: u32, pos: Vec2, dir: Vec2) -> Bullet {
    const SPEED_SCALE: f32 = 20.0; //  20u/t : [converted to u/s in vel_apply]
    const DAMAGE_SCALE: f32 = 7.0; //   7u/t : [converted to u/s in Physics trait]
    const HEALTH_SCALE: f32 = 2.0; //   2u/t : [converted to u/s in HealthRegen module]
    const LIFETIME_SCALE: f32 = 3.0; //  75t : 75 / TPS(25) = 3.0s
    const SIZE_SCALE: f32 = 0.5;

    let mut bbox = self.bbox.clone();
    bbox.radius *= cannon.mount.bbox.radius * SIZE_SCALE;

    let push = (7.0 / 3.0) * self.damage * self.absorb;

    let speed = Incr::new(self.speed * SPEED_SCALE);
    let damage = Incr::new(self.damage * DAMAGE_SCALE);
    let max_health = Incr::new(self.health * HEALTH_SCALE);
    let max_age = self.lifetime * LIFETIME_SCALE;

    use rand::Rng;
    let random = rand::rng().random_range(0.0..1.0) * cannon.barrel.spread;
    let initial_speed = speed.actual() + 30.0 - random;

    Bullet {
      data: BulletData {
        base: Entity {
          id,
          serial: 0,
          bbox,
          push,
          absorb: self.absorb,
          pos,
          prev_pos: pos,
          vel: dir * initial_speed,

          color: tank.color,
          health: max_health.actual(),
          max_health,
          damage,
        },
        owner_id: tank.id,
        weak: self.weak,
        speed,
        dir,
        spread: cannon.barrel.spread,

        age: 0.0,
        max_age,
      },
      modules: self.modules.iter().map(|m| m()).collect(),
    }
  }
}

pub trait BulletFactory {
  const MODEL: BulletModel;

  fn spawn(tid: u32, pos: Vec2, name: String) -> Bullet;
}
