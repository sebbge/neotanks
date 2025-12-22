use super::bullet::BasicBullet;
use super::cannon::{Cannon, MountPoint};
use super::{Tank, TankColor, TankData, TankFov, behavior};
use crate::Vec2;

impl Tank {
  pub fn new_arenacloser(id: u32, name: String, pos: Vec2) -> Self {
    let mass = 0.0;
    let radius = 64.0;
    let color = TankColor::Yellow as u32;
    let fov = TankFov::Furthest.scale();
    let health = 9999.0;
    let xp = 20000;

    let data = TankData::new(id, name, pos, mass, radius, color, fov, health, xp);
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
}
