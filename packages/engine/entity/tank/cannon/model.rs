use super::base::Increaseable;
use super::{Barrel, Cannon, Mount, bullet::BulletModel};
use crate::types::{Angle, Vec2};

pub struct CannonModel {
  pub dist: f32,
  pub angle_offset: Angle,

  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub vel_inheritance: f32,
  pub cadence: f32,

  pub retract: f32,
}
impl CannonModel {
  const BARREL_LENGTH_FACTOR: f32 = 1.9;
  const BARREL_WIDTH_FACTOR: f32 = 0.75;

  pub fn create(&self) -> Cannon {
    Cannon {
      mount: Mount {
        dir: Vec2::from_angle(0.0),
        dist: self.dist,
        angle_offset: self.angle_offset,
        barrel_length_f: Self::BARREL_LENGTH_FACTOR,
        barrel_width_f: Self::BARREL_WIDTH_FACTOR,
      },
      barrel: Barrel {
        bullet: self.bullet,
        pellets: self.pellets,
        spread: self.spread,
        vel_inherit_f: 0.0,
        cadence: Increaseable::new(self.cadence),
        cooldown: 0.0,
      },
      retract_f: self.retract,
      recoil: 0.0,
    }
  }
}
