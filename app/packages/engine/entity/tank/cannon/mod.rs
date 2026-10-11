mod factory;
pub use factory::*;

use crate::types::Vec2;

use crate::entity::bullet::{Bullet, factory::BulletModel};
#[non_exhaustive]
pub struct Cannon {
  pub index: u8,
  pub turret: Option<u8>,
  pub mount: Mount,
  pub barrel: Barrel,
  pub alive_bullets: u8,
  pub(crate) wait: u8,

  // visual
  pub retract_f: f32, // %
  pub recoil: f32,    // [0..1]
  pub shots: u8,
}
impl Cannon {
  const RECOIL_RETURN_SECS: f32 = 0.3; // (s)
  const MUZZLE_DEPTH: f32 = 1.5;

  #[inline]
  pub fn ready(&self, trigger: bool) -> bool {
    self.barrel.max_alive_bullets.map_or(trigger, |max| self.alive_bullets < max)
  }

  pub(crate) fn update(&mut self, dt: f32) {
    let recoil_decay_rate = 1.0 / Self::RECOIL_RETURN_SECS;
    self.recoil = (self.recoil - dt * recoil_decay_rate).max(0.0);
  }

  pub(crate) fn fire_into(
    &mut self,
    tank: &super::TankData,
    at: Vec2,
    facing: Angle<Radians>,
    ids: &mut crate::world::IdAllocator,
    out: &mut Vec<Bullet>,
  ) {
    if self.barrel.pellets == 0 {
      return;
    }
    use rand::Rng;
    let mut rng = rand::rng();

    self.recoil = 1.0;
    self.shots = self.shots.wrapping_add(1);
    self.wait = self.barrel.period;

    let mount_dir = self.mount.dir.rotate(self.mount.angle_offset).rotate(facing);
    let (_, dist_side) = self.mount.dist.split();
    let (dx, dy) = mount_dir.split();
    let world_mount_side = Vec2::new(-dy, dx);
    let scale = tank.scale();
    let bullet_radius = self.barrel.bullet.bbox.radius * self.mount.bbox.half_width();
    let muzzle = self.mount.tip - bullet_radius * Self::MUZZLE_DEPTH;
    let world_spawn = at + (mount_dir * muzzle + world_mount_side * dist_side) * scale;
    let base_shot_angle = facing + self.mount.angle_offset;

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

      let mut bullet = self.barrel.bullet.create(tank, self, ids.alloc(), world_spawn, dir);
      bullet.base.serial = ids.next_serial();
      out.push(bullet);
    }
    if self.barrel.max_alive_bullets.is_some() {
      self.alive_bullets = self.alive_bullets.saturating_add(self.barrel.pellets);
    }
  }
}

use crate::types::{Angle, IPoly, Radians};

pub struct Mount {
  pub dir: Vec2,
  pub dist: Vec2,
  pub tip: f32,
  pub angle_offset: Angle<Radians>,

  pub bbox: IPoly,
}

pub struct Barrel {
  pub secondary: bool,
  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub kickback: f32,
  pub max_alive_bullets: Option<u8>,
  pub period: u8,
}
