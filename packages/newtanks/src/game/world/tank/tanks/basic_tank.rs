use super::bullet::BasicBullet;
use super::cannon::{Cannon, MountPoint};
use super::{BASE_MAX_HEALTH, Tank, TankColor, TankData, TankFov, behavior};
use crate::{Vec2, game::world::stat_scale};

use rand::Rng;

const BASE_BULLET_RADIUS: f32 = 12.0;
const BASE_RELOAD: f32 = 0.6;

impl Tank {
  #[allow(unused)]
  pub fn new_basic(id: u32, name: String, pos: Vec2) -> Self {
    let mut rng = rand::rng();

    let mass = 5.0;
    let radius = 24.0;
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    let fov = TankFov::Nearest.scale();
    let health = BASE_MAX_HEALTH;
    let xp = 0;

    let data = TankData::new(id, name, pos, mass, radius, color, fov, health, xp);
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
}
