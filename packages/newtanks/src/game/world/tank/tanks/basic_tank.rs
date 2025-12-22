use super::bullet::BasicBullet;
use super::cannon::{Cannon, MountPoint};
use super::{BASE_MAX_HEALTH, Tank, TankColor, TankData, TankFov, TankStats, behavior};
use crate::InvMass;
use crate::{Vec2, game::world::stat_scale};

use rand::Rng;

const BASE_BULLET_RADIUS: f32 = 12.0;
const BASE_RELOAD: f32 = 0.6;

impl Tank {
  #[allow(unused)]
  pub fn new_basic(id: u32, name: String, pos: Vec2) -> Self {
    let radius = 24.0;
    let mass = 5.0;
    let fov = TankFov::Nearest.scale();

    let mut rng = rand::rng();
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;

    let mut tank = Tank {
      data: TankData {
        id,
        name,
        pos,
        vel: Vec2::ZERO,
        imass: InvMass::new(mass),
        angle: 0.0,
        base_radius: radius,
        radius,
        color,
        base_fov: fov,
        fov,
        health: BASE_MAX_HEALTH,
        max_health: BASE_MAX_HEALTH,
        regen_delay: 0.0,
        level: 1,
        xp: 0,
        kills: 0,
        stat_points: 0,
        stats: TankStats {
          health_regen: 0,
          max_health: 0,
          body_damage: 0,
          bullet_speed: 0,
          bullet_penetration: 0,
          bullet_damage: 0,
          reload: 0,
          movement_speed: 0,
        },
        input: Vec2::ZERO,
        target_angle: 0.0,
        shooting: false,
        shoot_cooldown: 0.0,
        invulnerable_timer: 0.0,
        body_damage_cooldown: 0.0,
      },
      behaviors: vec![],
      cannons: vec![],
      grow_on_lvl: true,
      no_body_damage: false,
    };

    tank.add_cannon(Cannon::new(
      MountPoint {
        dir: Vec2::from_angle(0.0),
        dist: 40.0,
        angle_offset: 0.0,
      },
      Box::new(BasicBullet(BASE_BULLET_RADIUS)),
      stat_scale(BASE_RELOAD, 0, 1.5),
    ));

    tank.add_behavior(behavior::BasicMovement);
    tank.add_behavior(behavior::BasicDamage);

    tank
  }
}
