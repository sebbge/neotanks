#![allow(unused)]
use super::EntityBase;
use crate::types::{Id, Radius, Rect, Vec2};

use super::tank::TankData;

//

pub trait BulletMovement: Send + Sync {
  fn update(&self, bullet: &mut BulletData, dt: f32, ctx: &BulletContext);
}

//

pub trait BulletEffect: Send + Sync {
  fn on_hit(&self, bullet: &mut BulletData, absorbed: f32);
}

//

pub type StillAlive = bool;

pub trait BulletFactory: Send + Sync {
  fn create(&self, tank_data: &TankData, pos: Vec2, vel: Vec2) -> Bullet;
}

pub struct BulletData {
  pub base: EntityBase,
  pub owner_id: Id,
}
impl BulletData {
  pub fn new(base: EntityBase, owner_id: Id) -> Self {
    Self { base, owner_id }
  }
  pub fn can_collide(&self) -> bool {
    (self.max_health - self.health) >= 0.05
  }

  pub fn hits(&self, target: Vec2, target_radius: f32) -> bool {
    let d = self.pos - target;
    d.length_squared() < (self.bbox.radius + target_radius).powi(2)
  }
}

pub struct BulletContext {
  pub cursor: Vec2,
  pub world_bounds: Rect,
}

pub struct Bullet {
  pub data: BulletData,
  movement: Box<dyn BulletMovement>,
  effect: Box<dyn BulletEffect>,
}
impl Bullet {
  pub fn new(data: BulletData, mov: impl BulletMovement + 'static, effect: impl BulletEffect + 'static) -> Self {
    Self {
      data,
      movement: Box::new(mov),
      effect: Box::new(effect),
    }
  }

  pub fn update(&mut self, dt: f32, ctx: &BulletContext) -> StillAlive {
    self.movement.update(&mut self.data, dt, ctx);
    self.health > 0.0 && ctx.world_bounds.contains(self.data.pos)
  }

  pub fn apply_damage(&mut self, absorbed: f32) {
    self.effect.on_hit(&mut self.data, absorbed);
  }
}

use std::ops::{Deref, DerefMut};
impl Deref for BulletData {
  type Target = EntityBase;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for BulletData {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}

impl Deref for Bullet {
  type Target = BulletData;
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}
impl DerefMut for Bullet {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}
