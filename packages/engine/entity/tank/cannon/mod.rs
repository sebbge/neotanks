use super::{TankData, bullet};
mod model;
pub use model::{CannonModel, CannonRenDef};

use crate::types::geo::Vec2;
use bullet::{Bullet, BulletModel};

#[non_exhaustive]
pub struct Cannon {
  pub mount: Mount,
  pub barrel: Barrel,

  pub retract_f: f32, // %
  pub recoil: f32,    // visual [0..1]
}
impl Cannon {
  const RECOIL_RETURN_SECS: f32 = 0.3; // (s)

  pub(crate) fn update(&mut self, dt: f32) {
    let recoil_decay_rate = 1.0 / Self::RECOIL_RETURN_SECS;
    self.recoil = (self.recoil - dt * recoil_decay_rate).max(0.0);
  }

  pub(crate) fn try_fire(&mut self, tank_data: &mut TankData) -> Vec<Bullet> {
    if self.barrel.pellets == 0 {
      return Vec::default();
    }

    use rand::Rng;

    self.recoil = 1.0;

    let mut rng = rand::rng();
    let pellet_count = self.barrel.pellets as usize;
    let mut bullets = Vec::with_capacity(pellet_count);

    let mount_dir = self.mount.dir.rotate(self.mount.angle_offset).rotate(tank_data.base.angle);
    let (dist_fwd, dist_side) = self.mount.dist.split();
    let (dx, dy) = mount_dir.split();
    let world_mount_side = Vec2::new(-dy, dx);
    let world_spawn = tank_data.base.pos + mount_dir * dist_fwd * 1.8 + world_mount_side * dist_side;
    let base_shot_angle = tank_data.base.angle + self.mount.angle_offset;

    for i in 0..self.barrel.pellets {
      let barrel_offset = if self.barrel.pellets > 1 {
        let span = self.barrel.spread;
        let step = span / (self.barrel.pellets as f32 - 1.0).max(1.0);
        -span * 0.5 + step * (i as f32)
      } else {
        0.0
      };

      let jitter = if self.barrel.spread > 0.0 {
        rng.random_range(-self.barrel.spread..self.barrel.spread)
      } else {
        0.0
      };

      let shot_angle = base_shot_angle + barrel_offset + jitter;
      let dir = Vec2::from_angle(shot_angle).normalized();

      let bullet = self.barrel.bullet.create(tank_data, world_spawn, dir, shot_angle, self.barrel.vel_inherit_f);

      if *tank_data.mass > 0.0 {
        let ratio = *bullet.mass / *tank_data.mass;
        tank_data.vel -= bullet.vel * ratio;
      }

      bullets.push(bullet);
    }

    bullets
  }
}

use crate::types::geo::{Angle, IPoly, Radians};

pub struct Mount {
  pub dir: Vec2,
  pub dist: Vec2,
  pub angle_offset: Angle<Radians>,

  pub bbox: IPoly,
}

pub struct Barrel {
  pub secondary: bool,
  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub vel_inherit_f: f32,
}
