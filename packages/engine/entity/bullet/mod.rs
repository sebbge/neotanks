use super::{base, tank::TankData};
use crate::types::{Id, Radius, Vec2};

mod behavior;
pub use behavior::{Behavior, Context};
//

pub struct BulletData {
  pub base: base::Entity,
  pub owner_id: Id,
  pub age: f32,
  pub max_age: f32,
}
impl BulletData {
  pub fn new(base: base::Entity, owner_id: Id) -> Self {
    Self {
      base,
      owner_id,
      age: 0.0,
      max_age: 3.0,
    }
  }

  pub fn can_collide(&self) -> bool {
    self.age >= 0.05
  }

  pub fn hits(&self, target: Vec2, target_radius: Radius) -> bool {
    let d = self.pos - target;
    d.length_squared() < (self.bbox.radius + target_radius).powi(2)
  }
}
//

pub struct Bullet {
  pub data: BulletData,
  behaviors: Vec<Box<dyn Behavior>>,
}
impl Bullet {
  pub fn new(data: BulletData) -> Self {
    Self {
      data,
      behaviors: Vec::default(),
    }
  }

  pub fn add_behavior(&mut self, b: impl Behavior) {
    self.behaviors.push(Box::new(b));
  }

  pub fn update(&mut self, dt: f32, ctx: &Context) -> base::behavior::StillAlive {
    self.data.age += dt;

    self.behaviors.retain(|b| match b.on_update(&mut self.data, dt, ctx) {
      base::behavior::Action::Keep => true,
      base::behavior::Action::Remove => false,
    });

    self.health > 0.0 && self.data.age <= self.data.max_age && ctx.world_bounds.contains(self.data.pos)
  }

  pub fn hit(&mut self, damage: f32) {
    for b in &mut self.behaviors {
      b.on_hit(&mut self.data, damage);
    }
  }
}
//

pub trait BulletFactory: Send + Sync + 'static {
  fn create(&self, tank: &TankData, pos: Vec2, vel: Vec2) -> Bullet;
}
