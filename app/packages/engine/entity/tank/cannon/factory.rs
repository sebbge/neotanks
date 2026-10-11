use super::{Barrel, BulletModel, Cannon, Mount};
use crate::types::{Angle, Degrees, IPoly, Vec2};

pub struct CannonPart {
  pub offset: Vec2,
  pub bbox: IPoly,
}

pub struct CannonModel {
  pub dist: Vec2,
  pub angle_offset: Angle<Degrees>,
  pub bbox: IPoly,
  pub parts: &'static [CannonPart],

  pub secondary: bool,
  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub kickback: f32,
  pub max_alive_bullets: Option<u8>,
  pub period: u8,
  pub retract: f32,
}
impl CannonModel {
  pub fn tip(&self) -> f32 {
    let (x, _) = self.dist.split();
    self.parts.iter().fold(x + self.bbox.radius, |tip, p| tip.max(x + p.offset.split().0 + p.bbox.radius))
  }

  pub fn create(&self, index: u8, turret: Option<u8>) -> Cannon {
    Cannon {
      index,
      turret,
      alive_bullets: 0,
      mount: Mount {
        dir: Vec2::from_angle(Angle::ZERO),
        dist: self.dist,
        tip: self.tip(),
        angle_offset: self.angle_offset.to_radians(),
        bbox: self.bbox.clone(),
      },
      barrel: Barrel {
        secondary: self.secondary,
        bullet: self.bullet,
        pellets: self.pellets,
        spread: self.spread,
        kickback: self.kickback,
        max_alive_bullets: self.max_alive_bullets,
        period: self.period.max(1),
      },
      wait: 0,
      retract_f: self.retract,
      recoil: 0.0,
      shots: 0,
    }
  }
}
