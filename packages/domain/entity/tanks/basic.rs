use super::{TankColor, TankFov};
use engine::entity::bullet::factory::*;
use engine::entity::tank::factory::*;

use crate::modules::{
  bullet::{Penetration, Projectile},
  common::damage::BasicDamage,
  tank::{BasicMovement, Upgradable},
};

pub struct Basic;
impl TankFactory for Basic {
  const MODEL: TankModel = TankModel {
    mid: 1,
    mass: 5.0,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    regen_speed: 2.0,
    cadence: 0.6,
    acceleration: 765.0,
    max_speed: 306.0,

    modules: &[mod_!(BasicMovement(false)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[CannonModel {
      dist: Vec2::new(20.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(24.0),

      secondary: false,
      bullet: &BulletModel {
        bbox: RPoly::circle(1.0),
        mass: 1.0,
        speed: 1.0,
        health: 1.0,
        damage: 1.0,
        lifetime: 1.0,
        absorb: 1.0,

        weak: false,
        modules: &[mod_!(Projectile), mod_!(Penetration { stat_penetration: 0 })],
      },
      pellets: 1,
      spread: 0.08,
      vel_inheritance: 0.0,
      retract: 0.2,
    }],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();

    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}
