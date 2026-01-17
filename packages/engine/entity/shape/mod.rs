use super::base;
use crate::types::geo::{Angle, Rect, Vec2};

mod data;
pub use data::ShapeData;

mod model;
pub use model::{ShapeFactory, ShapeModel};

#[non_exhaustive]
pub struct Shape {
  pub data: ShapeData,
  // pub behaviors: bool,
}
impl Shape {
  pub const DEATH_TIMER: f32 = 0.25;
  pub(crate) fn update(&mut self, dt: f32, bounds: &Rect) {
    use rand::Rng;

    let d = Angle::radians(self.spin_speed * dt);
    self.base.angle += d;

    self.drift_timer -= dt;
    if self.drift_timer <= 0.0 {
      let mut rng = rand::rng();
      self.drift_angle = Angle::random(&mut rng);
      self.drift_timer = rng.random_range(12.0..24.0);
    }

    let drift_speed = 12.0;
    self.data.base.vel += Vec2::from_angle_scaled(self.drift_angle, drift_speed * dt);

    self.data.base.pos += self.vel * dt;

    let friction = 3.0;
    self.base.vel *= 1.0 / (1.0 + friction * dt);

    self.base.pos = bounds.clamp_circle(self.base.pos, self.base.bbox.radius);

    if self.base.health <= 0.0 {
      self.death_timer -= dt;
    }
  }
}
