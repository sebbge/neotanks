#![allow(unused)]
use super::bullet::BasicBullet;
use super::cannon::{Cannon, MountPoint};
use super::{BASE_RELOAD, BasicMovement, STAT_MULTIPLIER, Tank, TankData, TankStats};
use crate::game::Vec2;

use std::sync::Arc;

impl Tank {
  pub fn new_arenacloser(id: u32, name: String, pos: Vec2) -> Self {
    let radius = 64.0;

    let tank = TankData {
      id,
      name,
      pos,
      vel: Vec2::ZERO,
      angle: 0.0,
      base_radius: radius,
      radius,
      color: 0xFFEE8C,
      health: 10000.0,
      max_health: 10000.0,
      regen_delay: 0.0,
      level: 45,
      xp: 0,
      kills: 0,
      stat_points: 0,
      stats: TankStats {
        body_damage: 255,
        bullet_damage: 255,
        bullet_penetration: 255,
        bullet_speed: 24,
        health_regen: 255,
        max_health: 255,
        movement_speed: 7,
        reload: 7,
      },
      input: Vec2::ZERO,
      target_angle: 0.0,
      shooting: false,
      shoot_cooldown: 0.0,
      invulnerable_timer: 3.0,
      body_damage_cooldown: 0.0,
    };

    let cannon = Cannon::new(
      MountPoint {
        dir: Vec2::from_angle(0.0),
        dist: 40.0,
        angle_offset: 0.0,
      },
      Arc::new(BasicBullet(32.0)),
      0.5,
    );

    Tank {
      data: tank,
      movement: Arc::new(BasicMovement),
      cannons: vec![cannon],
      grow_on_lvl: false,
    }
  }
}
