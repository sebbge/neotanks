mod factory;
pub use factory::*;

use crate::types::Vec2;

use crate::entity::bullet::{Bullet, factory::BulletModel};
#[non_exhaustive]
pub struct Cannon {
  pub mount: Mount,
  pub barrel: Barrel,

  // visual
  pub retract_f: f32, // %
  pub recoil: f32,    // [0..1]
}
impl Cannon {
  const RECOIL_RETURN_SECS: f32 = 0.3; // (s)

  pub(crate) fn update(&mut self, dt: f32) {
    let recoil_decay_rate = 1.0 / Self::RECOIL_RETURN_SECS;
    self.recoil = (self.recoil - dt * recoil_decay_rate).max(0.0);
  }

  pub(crate) fn fire_into(
    &mut self,
    tank: &mut super::TankData,
    ids: &mut crate::world::IdAllocator,
    out: &mut Vec<Bullet>,
  ) {
    if self.barrel.pellets == 0 {
      return;
    }
    use rand::Rng;
    let mut rng = rand::rng();

    self.recoil = 1.0;

    let mount_dir = self.mount.dir.rotate(self.mount.angle_offset).rotate(tank.i_angle);
    let (dist_fwd, dist_side) = self.mount.dist.split();
    let (dx, dy) = mount_dir.split();
    let world_mount_side = Vec2::new(-dy, dx);
    let world_spawn = tank.pos + mount_dir * dist_fwd + world_mount_side * dist_side;
    let base_shot_angle = tank.i_angle + self.mount.angle_offset;

    for i in 0..self.barrel.pellets {
      let barrel_offset = if self.barrel.pellets > 1 {
        let step = self.barrel.spread / (self.barrel.pellets as f32 - 1.0).max(1.0);
        -self.barrel.spread * 0.5 + step * (i as f32)
      } else {
        0.0
      };

      let jitter =
        if self.barrel.spread > 0.0 { rng.random_range(-self.barrel.spread..self.barrel.spread) } else { 0.0 };

      let shot_angle = base_shot_angle + barrel_offset + jitter;
      let dir = Vec2::from_angle(shot_angle).normalized();

      let bullet = self.barrel.bullet.create(tank, self, ids.alloc(), world_spawn, dir);

      // TODO: recoil in module
      if tank.base.absorb > 0.0 {
        let recoil = bullet.base.push * tank.base.absorb;
        tank.base.vel.offset(-dir * recoil);
      }

      out.push(bullet);
    }
  }
}

use crate::types::{Angle, IPoly, Radians};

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
}
