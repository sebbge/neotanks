#![allow(unused)]
use super::{BulletContext, BulletData};

const BULLET_DRAG: f32 = 0.4;

pub trait BulletMovement: Send + Sync {
  fn update(&self, bullet: &mut BulletData, dt: f32, ctx: &BulletContext);
}

mod projectile;
pub use projectile::Projectile;

mod anchor;
pub use anchor::Anchor;

mod drone;
pub use drone::Drone;
