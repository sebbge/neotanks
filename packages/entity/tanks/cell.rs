use super::{TankColor, TankFov};
use engine::entity::bullet::factory::*;
use engine::entity::tank::factory::*;

use crate::modules::{
  common::damage::BasicDamage,
  tank::{BasicMovement, Upgradable},
};

pub struct Cell;
impl TankFactory for Cell {
  const MODEL: TankModel = TankModel {
    mid: 0,
    mass: 5.0,
    bbox: RPoly::circle(16.0),
    fov: TankFov::Nearest.scale(),

    max_health: 100.0,
    regen_speed: 2.0,
    damage: 10.0,
    cadence: 0.6,
    acceleration: 600.0,
    max_speed: 224.0,

    modules: &[mod_!(BasicMovement(false)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();

    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}
