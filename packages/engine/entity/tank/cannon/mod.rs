use super::{TankData, base, bullet};
use crate::types::Vec2;

use bullet::{Bullet, BulletModel};

mod data;
pub use data::{Barrel, Mount};
mod model;
pub use model::CannonModel;

#[non_exhaustive]
pub struct Cannon {
  pub mount: Mount,
  pub barrel: Barrel,

  pub retract_f: f32, // visual retraction factor
  pub recoil: f32,    // visual recoil [0..1]
}
impl Cannon {
  const RECOIL_RETURN_SECS: f32 = 0.5; // (s)
  const RECOIL_IMPULSE: f32 = 50.0;

  pub(crate) fn update(&mut self, dt: f32) {
    self.barrel.cooldown = (self.barrel.cooldown - dt).max(0.0);

    let recoil_decay_rate = 1.0 / Self::RECOIL_RETURN_SECS;
    self.recoil = (self.recoil - dt * recoil_decay_rate).max(0.0);
  }

  pub(crate) fn try_fire(&mut self, tank_data: &mut TankData) -> Vec<Bullet> {
    use rand::Rng;

    if self.barrel.cooldown > 0.0 || self.barrel.pellets == 0 {
      return vec![];
    }

    self.barrel.cadence.stat_reduce(tank_data.stats.reload, 1.5);
    self.barrel.cooldown = self.barrel.cadence.actual();

    self.recoil = 1.0;

    let mut rng = rand::rng();
    let pellet_count = self.barrel.pellets as usize;
    let mut bullets = Vec::with_capacity(pellet_count);

    let world_mount_dir = self.mount.dir.rotate(tank_data.base.angle);
    let world_spawn = tank_data.base.pos + world_mount_dir * self.mount.dist;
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

      let bullet = self.barrel.bullet.create(tank_data, world_spawn, dir, self.barrel.vel_inherit_f);

      let bullet_dir = bullet.vel.normalized();
      tank_data.base.vel -= bullet_dir * Self::RECOIL_IMPULSE;

      bullets.push(bullet);
    }

    bullets
  }
}
// impl Cannon {
//   fn new(mount: Mount, bulletf: BulletModel, reload_time: base::Increaseable<f32>, retract: f32) -> Self {
//     Self {
//       mount,
//       barrel: Barrel {
//         bullet: bulletf,
//         pellets: 1,
//         spread: 0.1,
//         vel_inherit_f: Some(0.0),
//         cadence: reload_time,
//         cooldown: 0.0,
//       },

//       retract_f: retract,
//       recoil: 0.0,
//     }
//   }
// }
