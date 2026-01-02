use super::base::{BoundingBox, IPoly};
use super::{Barrel, Cannon, Mount, bullet::BulletModel};
use crate::types::{Angle, Degrees, Radians, Vec2};

pub struct CannonModel {
  pub dist: Vec2,
  pub angle_offset: Angle<Degrees>,
  pub bbox: IPoly,

  pub secondary: bool,
  pub bullet: &'static BulletModel,
  pub pellets: u8,
  pub spread: f32,
  pub vel_inheritance: f32,
  pub retract: f32,
}
impl CannonModel {
  pub fn create(&self) -> Cannon {
    Cannon {
      mount: Mount {
        dir: Vec2::from_angle(Angle::ZERO),
        dist: self.dist,
        angle_offset: self.angle_offset.to_radians(),
        bbox: self.bbox.clone(),
      },
      barrel: Barrel {
        secondary: self.secondary,
        bullet: self.bullet,
        pellets: self.pellets,
        spread: self.spread,
        vel_inherit_f: 0.0,
      },
      retract_f: self.retract,
      recoil: 0.0,
    }
  }
}

pub struct CannonRenDef {
  pub dist: Vec2,
  pub angle_offset: Angle<Radians>,
  pub bbox: IPoly,
  pub retract: f32,
  pub bullet_bbox: BoundingBox,
}
impl CannonModel {
  pub fn render_ref(&self, tank_radius: f32) -> CannonRenDef {
    CannonRenDef {
      dist: self.dist / tank_radius,
      angle_offset: self.angle_offset.to_radians(),
      bbox: self.bbox.clone(),
      retract: self.retract,
      bullet_bbox: self.bullet.bbox.clone(),
    }
  }
}
