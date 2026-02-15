use super::{TankColor, TankFov};
use engine::entity::bullet::factory::*;
use engine::entity::tank::factory::*;

use crate::modules::{bullet::Projectile, common::damage::Invincible, tank::BasicMovement};

pub struct ArenaCloser;
impl TankFactory for ArenaCloser {
  const MODEL: TankModel = TankModel {
    mid: 777,
    mass: 0.0,
    bbox: RPoly::circle(72.0),
    fov: TankFov::Furthest.scale(),

    max_health: 9999.0,
    regen_speed: 2.0,
    damage: 0.0,
    cadence: 0.4,
    acceleration: 600.0,
    max_speed: 400.0,

    modules: &[mod_!(BasicMovement(false)), mod_!(Invincible)],
    cannons: &[CannonModel {
      dist: Vec2::new(20.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(72.0),

      secondary: false,
      bullet: &BulletModel {
        weak: false,
        speed: 800.0,
        speed_f: 0.0,
        health: 10.0,
        health_f: 0.0,
        damage: 300.0,
        damage_f: 0.0,
        mass: 1.0,
        bbox: RPoly::circle(32.0),

        modules: &[mod_!(Projectile)],
      },
      pellets: 1,
      spread: 0.0,
      vel_inheritance: 0.0,
      retract: 0.1,
    }],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    let color = TankColor::Yellow as u32;
    Self::MODEL.create(tid, pos, name, color, 20000)
  }
}
