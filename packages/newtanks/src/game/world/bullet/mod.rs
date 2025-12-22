#![allow(unused)]
use super::tank::TankData;
use crate::{Radius, Rect, Vec2};

//
mod movement;
use movement::BulletMovement;

//
mod effect;
use effect::BulletEffect;

// factories
mod factories;
pub use factories::*;

pub type StillAlive = bool;

pub trait BulletFactory: Send + Sync {
  fn create(&self, tank_data: &TankData, pos: Vec2, vel: Vec2) -> Bullet;
}

pub struct BulletData {
  pub id: u32,
  pub owner_id: u32,
  pub pos: Vec2,
  pub vel: Vec2,
  pub radius: Radius,
  pub damage: f32,
  pub penetration: f32,
  pub color: u32,
  pub lifetime: f32,
  pub age: f32,
}
impl BulletData {
  pub fn can_collide(&self) -> bool {
    self.age > 0.05
  }

  pub fn hits(&self, target: Vec2, target_radius: f32) -> bool {
    let d = self.pos - target;
    d.length_squared() < (self.radius + target_radius).powi(2)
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
    self.data.lifetime > 0.0 && ctx.world_bounds.contains(self.data.pos)
  }

  pub fn apply_damage(&mut self, absorbed: f32) {
    self.effect.on_hit(&mut self.data, absorbed);
  }
}
