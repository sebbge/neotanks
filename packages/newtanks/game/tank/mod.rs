#![allow(unused)]
use engine::{
  entity::{
    BoundingBox, EntityBase, stat_scale,
    tank::{
      BASE_MAX_HEALTH, Tank, TankColor, TankData, TankFov,
      cannon::{Cannon, MountPoint},
    },
  },
  types::{InvMass, Vec2},
};

use super::bullet::BasicBullet;
use rand::Rng;

mod behavior;

const BASE_BULLET_RADIUS: f32 = 12.0;
const BASE_RELOAD: f32 = 0.6;
pub fn new_basic(id: u32, pos: Vec2, name: String) -> Tank {
  let mut rng = rand::rng();

  let base = EntityBase {
    id,
    pos,
    vel: Vec2::ZERO,
    angle: 0.0,
    mass: InvMass::new(5.0),
    color: [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32,
    health: BASE_MAX_HEALTH,
    max_health: BASE_MAX_HEALTH,
    damage: 10.0,
    bbox: BoundingBox::circle(24.0),
  };

  let fov = TankFov::Nearest.scale();
  let xp = 0;
  let data = TankData::new(base, name, fov, xp);

  let mut tank = Tank::new(data);

  tank.add_cannon(Cannon::new(
    MountPoint {
      dir: Vec2::from_angle(0.0),
      dist: 40.0,
      angle_offset: 0.0,
    },
    Box::new(BasicBullet(BASE_BULLET_RADIUS)),
    stat_scale(BASE_RELOAD, 0, 1.5),
  ));

  tank.add_behavior(behavior::BasicMovement(true));
  tank.add_behavior(behavior::BasicDamage);

  tank
}

#[allow(unused)]
pub fn new_arenacloser(id: u32, pos: Vec2, name: String) -> Tank {
  let base = EntityBase {
    id,
    pos,
    vel: Vec2::ZERO,
    angle: 0.0,
    mass: InvMass::new(0.0),
    color: TankColor::Yellow as u32,
    health: 9999.0,
    max_health: 9999.0,
    damage: 0.0,
    bbox: BoundingBox::circle(64.0),
  };

  let fov = TankFov::Furthest.scale();
  let xp = 20000;
  let data = TankData::new(base, name, fov, xp);

  let mut tank = Tank::new(data);

  tank.add_cannon(Cannon::new(
    MountPoint {
      dir: Vec2::from_angle(0.0),
      dist: 40.0,
      angle_offset: 0.0,
    },
    Box::new(BasicBullet(32.0)),
    0.5,
  ));

  tank.add_behavior(behavior::BasicMovement(false));
  tank.add_behavior(behavior::Invincible);

  tank
}
