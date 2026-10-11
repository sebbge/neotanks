use super::{TankData, cannon::CannonModel};
use crate::entity::bullet::ShotProfile;
use crate::types::{Angle, Radians, Vec2};

pub struct TurretModel {
  pub offset: Vec2,
  pub radius: f32,
  pub cadence: f32,
  pub cannons: &'static [CannonModel],
}
impl TurretModel {
  pub(crate) fn create(&self) -> Turret {
    let facing = if self.offset.length_squared() > 0.0 { self.offset.angle() } else { 0.0 };
    Turret {
      offset: self.offset,
      radius: self.radius,
      cadence: self.cadence,
      tip: self.cannons.iter().map(CannonModel::tip).fold(self.radius, f32::max),
      shot: self.cannons.first().map(|c| c.bullet.profile()).unwrap_or_default(),
      angle: Angle::radians(facing),
      trigger: false,
      cooldown: 0.0,
    }
  }
}

#[non_exhaustive]
pub struct Turret {
  pub offset: Vec2,
  pub radius: f32,
  pub cadence: f32,
  pub tip: f32,
  pub shot: ShotProfile,
  pub angle: Angle<Radians>,
  pub trigger: bool,
  pub(crate) cooldown: f32,
}
impl Turret {
  #[inline]
  pub fn pos(&self, tank: &TankData) -> Vec2 {
    tank.pos + self.offset.rotate(tank.i_angle) * tank.scale()
  }

  #[inline]
  pub fn muzzle(&self, tank: &TankData) -> f32 {
    self.tip * tank.scale()
  }
}
