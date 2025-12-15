#![allow(unused)]
use super::bullet::BasicBullet;
use super::cannon::{Cannon, MountPoint};
use super::{
  BASE_BULLET_RADIUS, BASE_MAX_HEALTH, BASE_RELOAD, BasicMovement, STAT_MULTIPLIER, Tank, TankData, TankStats,
};
use crate::game::Vec2;

use rand::Rng;
use std::sync::Arc;

impl Tank {
  pub fn new_basic(id: u32, name: String, pos: Vec2) -> Self {
    let radius = 24.0;

    let colors: [u32; 4] = [
      0x00B2E1, // blue
      0xF14E54, // red
      0x00E16E, // green
      0xBF7FF5, // purple
    ];
    let color = colors[rand::thread_rng().gen_range(0..colors.len())];

    let custom_tank = TankData {
      id,
      name,
      pos,
      vel: Vec2::ZERO,
      angle: 0.0,
      base_radius: radius,
      radius,
      color,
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
    };

    let reload = BASE_RELOAD / (1.0 + 0_f32 * STAT_MULTIPLIER * 1.5);

    let cannon = Cannon::new(
      MountPoint {
        dir: Vec2::from_angle(0.0),
        dist: 40.0,
        angle_offset: 0.0,
      },
      Arc::new(BasicBullet(BASE_BULLET_RADIUS)),
      reload,
    );

    Tank {
      data: custom_tank,
      movement: Arc::new(BasicMovement),
      cannons: vec![cannon],
      grow_on_lvl: true,
    }
  }
}
