use super::bullet::BasicBullet;
use super::cannon::{Cannon, MountPoint};
use super::{Tank, TankColor, TankData, TankStats, behavior};
use crate::{InvMass, Vec2};

use std::sync::Arc;

impl Tank {
  pub fn new_arenacloser(id: u32, name: String, pos: Vec2) -> Self {
    let radius = 64.0;

    let tank = TankData {
      id,
      name,
      pos,
      vel: Vec2::ZERO,
      imass: InvMass::new(0.0),
      angle: 0.0,
      base_radius: radius,
      radius,
      color: TankColor::Yellow as u32,
      health: 10000.0,
      max_health: 10000.0,
      regen_delay: 0.0,
      level: 45,
      xp: 0,
      kills: 0,
      stat_points: 0,
      stats: TankStats {
        body_damage: 0,
        bullet_damage: 255,
        bullet_penetration: 255,
        bullet_speed: 24,
        health_regen: 255,
        max_health: 255,
        movement_speed: 7,
        reload: 16,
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
      behaviors: vec![Arc::new(behavior::BasicMovement), Arc::new(behavior::Invincible)],
      cannons: vec![cannon],
      grow_on_lvl: false,
      no_body_damage: true,
    }
  }
}
