use super::{TankData, base};
use crate::types::{Radius, Vec2};

mod data;
pub use data::{Behavior, BulletData, Context};
mod model;
pub use model::BulletModel;

#[non_exhaustive]
pub struct Bullet {
  pub(crate) data: BulletData,
  behaviors: Vec<Box<dyn Behavior>>,
}
impl Bullet {
  pub(crate) fn update(&mut self, dt: f32, ctx: &Context) -> base::behavior::StillAlive {
    self.data.age += dt;
    self.behaviors.retain(|b| b.on_update(&mut self.data, dt, ctx).keep());
    self.health > 0.0 && self.data.age <= self.data.max_age && ctx.world_bounds.contains(self.data.pos)
  }

  //TODO: unify hit() & hits()
  pub(crate) fn hit(&mut self, damage: f32) {
    for b in &mut self.behaviors {
      b.on_hit(&mut self.data, damage);
    }
  }

  pub(crate) fn hits(&self, target: Vec2, target_radius: Radius) -> bool {
    let d = self.pos - target;
    d.length_squared() < (self.bbox.radius + target_radius).powi(2)
  }

  pub(crate) fn can_collide(&self) -> bool {
    self.age >= 0.05
  }
}
impl Bullet {
  fn new(data: BulletData) -> Self {
    Self {
      data,
      behaviors: Vec::default(),
    }
  }

  pub fn add_behavior(&mut self, b: impl Behavior) {
    self.behaviors.push(Box::new(b));
  }
}
