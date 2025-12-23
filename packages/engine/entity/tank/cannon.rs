use crate::types::Vec2;

use super::super::bullet::{Bullet, BulletFactory};
use super::TankData;
use rand::Rng;

const BASE_BULLET_SPREAD: f32 = 0.1;
const BASE_RECOIL: f32 = 50.0;

pub struct MountPoint {
  pub dir: Vec2,
  pub dist: f32,
  pub angle_offset: f32,
}

pub struct Cannon {
  pub mount: MountPoint,
  pub bullet_factory: Box<dyn BulletFactory>,
  pub cooldown: f32,
  pub reload_time: f32,
  pub barrels: u8,
  pub spread: f32,
  pub inherit_velocity: f32,
}

impl Cannon {
  pub fn new(mount: MountPoint, bullet_factory: Box<dyn BulletFactory>, reload_time: f32) -> Self {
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

  pub fn try_fire(&mut self, tank_data: &mut TankData) -> Vec<Bullet> {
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

      let world_mount_dir = self.mount.dir.rotate(tank_data.base.angle);
      let world_spawn = tank_data.base.pos + world_mount_dir * self.mount.dist;

      let shot_angle = tank_data.base.angle + self.mount.angle_offset + barrel_offset + jitter;
      let dir = Vec2::from_angle(shot_angle).normalized();

      let bullet = self.bullet_factory.create(tank_data, world_spawn, dir);

      let mut bullet = bullet;
      bullet.data.vel += tank_data.base.vel * self.inherit_velocity;

      let bullet_dir = bullet.data.vel.normalized();
      tank_data.base.vel -= bullet_dir * BASE_RECOIL;

      bullets.push(bullet);
    }

    bullets
  }
}
