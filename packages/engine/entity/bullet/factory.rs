use super::{Bullet, BulletData, BulletModule};
use crate::entity::tank::cannon::Cannon;
use crate::entity::{Entity, tank::TankData};
use crate::types::{Incr, Mass, Vec2};

// re-exports
pub use crate::entity::mod_;
pub use crate::types::{IPoly, RPoly};

pub struct BulletModel {
  pub bbox: RPoly,
  pub mass: f32,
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
    use rand::Rng;
    let random = rand::rng().random_range(0.0..1.0);

    let health = (1.5 * tank.stats.bullet_penetration as f32 + 2.0) * self.health;
    let damage = (7.0 + tank.stats.bullet_damage as f32 * 3.0) * self.damage;
    let speed = (400.0 + tank.stats.bullet_speed as f32 * 75.0) * self.speed;
    let speed = speed + 30.0 - random * cannon.barrel.spread; // variation
    let max_age = self.lifetime * 3.0; //TODO review

    let mut bbox = self.bbox.clone();
    let barrel_width = cannon.mount.bbox.radius;
    bbox.radius *= barrel_width * 0.4;

    let mass = *tank.mass * self.mass;
    let vel = dir * speed + tank.vel * cannon.barrel.vel_inherit_f;
    let push = (7.0 / 3.0 + tank.stats.bullet_damage as f32) * self.damage * self.absorb;
    Bullet {
      data: BulletData {
        base: Entity {
          id,
          pos,
          vel,
          mass: Mass::new(mass),
          color: tank.color,
          health,
          max_health: Incr::new(health),
          damage: Incr::new(damage),
          bbox,
          absorb: self.absorb,
          push,
        },
        owner_id: tank.id,
        weak: self.weak,
        max_speed: speed,

        age: 0.0,
        max_age,
        t_death: Bullet::DEATH_TIMER,
      },
      modules: self.modules.iter().map(|m| m()).collect(),
    }
  }
}

pub trait BulletFactory {
  const MODEL: BulletModel;

  fn spawn(tid: u32, pos: Vec2, name: String) -> Bullet;
}
