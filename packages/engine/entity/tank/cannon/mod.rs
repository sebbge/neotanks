use super::{
  TankData,
  base::Increaseable,
  bullet::{Bullet, BulletFactory},
};
use crate::types::{Angle, Vec2};
use rand::Rng;

pub struct Mount {
  pub dir: Vec2,
  pub dist: f32,
  pub angle_offset: Angle,
}

pub struct Cannon {
  pub mount: Mount,
  pub bulletf: Box<dyn BulletFactory>,
  pub barrels: u8,
  pub spread: f32,

  // visual only, relative to tank radius
  pub barrel_length_factor: f32,
  pub barrel_width_factor: f32,
  pub retract_factor: f32,

  // visual recoil state [0..1]
  pub recoil: f32,

  pub reload_time: Increaseable<f32>,
  // pub inherit_velocity: f32,
  pub cooldown: f32,
}

impl Cannon {
  pub fn new(mount: Mount, bulletf: impl BulletFactory, reload_time: Increaseable<f32>, retract: f32) -> Self {
    Self {
      mount,
      bulletf: Box::new(bulletf),
      cooldown: 0.0,
      reload_time,
      barrels: 1,
      spread: 0.1,
      barrel_length_factor: 1.9,
      barrel_width_factor: 0.75,
      retract_factor: retract,
      recoil: 0.0,
      // inherit_velocity: 0.0,
    }
  }

  pub fn update(&mut self, dt: f32) {
    self.cooldown = (self.cooldown - dt).max(0.0);

    self.recoil = (self.recoil - dt * 2.0).max(0.0);
  }

  pub fn try_fire(&mut self, tank_data: &mut TankData) -> Vec<Bullet> {
    if self.cooldown > 0.0 {
      return vec![];
    }
    let mut reload_time = self.reload_time;
    reload_time.stat_reduce(tank_data.stats.reload, 1.5);
    self.cooldown = reload_time.actual();

    // start recoil when firing
    self.recoil = 1.0;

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

      let bullet = self.bulletf.create(tank_data, world_spawn, dir);

      // bullet.data.vel += tank_data.base.vel * self.inherit_velocity;

      let bullet_dir = bullet.data.vel.normalized();
      tank_data.base.vel -= bullet_dir * 50.0; // 50.0 recoil factor

      bullets.push(bullet);
    }

    bullets
  }
}
