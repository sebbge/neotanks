use crate::Vec2;
use rand::Rng;
use std::sync::Arc;

use super::bullet::{Bullet, BulletFactory};

const BASE_BULLET_SPREAD: f32 = 0.1;
const BASE_RECOIL: f32 = 50.0;

#[derive(Clone)]
pub struct MountPoint {
  pub dir: Vec2,
  pub dist: f32,
  pub angle_offset: f32, // r
}

#[derive(Clone)]
pub struct Cannon {
  pub mount: MountPoint,
  pub bullet_factory: Arc<dyn BulletFactory>,
  pub cooldown: f32,
  pub reload_time: f32,
  pub barrels: u8,
  pub spread: f32,
  pub inherit_velocity: f32, // factor 0.0-1.0
}

impl Cannon {
  pub fn new(mount: MountPoint, bullet_factory: Arc<dyn BulletFactory>, reload_time: f32) -> Self {
    Self {
      mount,
      bullet_factory,
      cooldown: 0.0,
      reload_time,
      barrels: 1,
      spread: BASE_BULLET_SPREAD,
      inherit_velocity: 0.0,
    }
  }

  pub fn update(&mut self, dt: f32) {
    self.cooldown = (self.cooldown - dt).max(0.0);
  }

  pub fn ready(&self) -> bool {
    self.cooldown <= 0.0
  }

  #[allow(clippy::too_many_arguments)]
  pub fn try_fire(
    &mut self,
    owner_id: u32,
    tank_pos: Vec2,
    tank_vel: &mut Vec2,
    tank_angle: f32,
    tank_color: u32,
    speed_stat: u8,
    damage_stat: u8,
    penetration_stat: u8,
  ) -> Vec<Bullet> {
    if !self.ready() {
      return vec![];
    }
    self.cooldown = self.reload_time;

    let mut rng = rand::rng();
    let mut bullets = Vec::with_capacity(self.barrels as usize);

    for i in 0..self.barrels {
      let barrel_offset = if self.barrels > 1 {
        let span = self.spread;
        let step = span / (self.barrels as f32 - 1.0).max(1.0);
        -span * 0.5 + step * (i as f32)
      } else {
        0.0
      };

      let jitter = if self.spread > 0.0 {
        rng.random_range(-self.spread..self.spread)
      } else {
        0.0
      };

      let world_mount_dir = self.mount.dir.rotate(tank_angle);
      let world_spawn = tank_pos + world_mount_dir * self.mount.dist;

      let shot_angle = tank_angle + self.mount.angle_offset + barrel_offset + jitter;
      let dir = Vec2::from_angle(shot_angle).normalized();

      let bullet =
        self.bullet_factory.create(owner_id, world_spawn, dir, tank_color, speed_stat, damage_stat, penetration_stat);

      let mut bullet = bullet;
      bullet.data.vel += *tank_vel * self.inherit_velocity;

      // recoil
      let bullet_dir = bullet.data.vel.normalized();
      *tank_vel -= bullet_dir * BASE_RECOIL;

      bullets.push(bullet);
    }

    bullets
  }
}
