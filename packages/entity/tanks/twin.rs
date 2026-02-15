use super::{TankColor, TankFov};
use engine::entity::bullet::factory::*;
use engine::entity::tank::factory::*;

use crate::modules::{
  bullet::Projectile,
  common::damage::BasicDamage,
  tank::{BasicMovement, Upgradable},
};

pub struct Twin;
impl TankFactory for Twin {
  const MODEL: TankModel = TankModel {
    mid: 2,
    mass: 5.0,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 100.0,
    regen_speed: 2.0,
    damage: 10.0,
    cadence: 0.6,
    acceleration: 600.0,
    max_speed: 224.0,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[
      CannonModel {
        dist: Vec2::new(22.0, -12.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          weak: false,
          speed: 400.0,
          speed_f: 1.0,
          health: 2.0,
          health_f: 1.0,
          damage: 2.0,
          damage_f: 1.0,
          mass: 24.0,
          bbox: RPoly::circle(10.0),

          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.1,
        vel_inheritance: 0.0,
        retract: 0.4,
      },
      CannonModel {
        dist: Vec2::new(22.0, 12.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(24.0),

        secondary: true,
        bullet: &BulletModel {
          weak: false,
          speed: 400.0,
          speed_f: 1.0,
          health: 2.0,
          health_f: 1.0,
          damage: 2.0,
          damage_f: 1.0,
          mass: 24.0,
          bbox: RPoly::circle(10.0),

          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.1,
        vel_inheritance: 1.0,
        retract: 0.4,
      },
    ],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();

    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}
