use super::Shape;
use crate::entity::base::physics::{Collidable, CollideWith, Physics, Updatable};
use crate::types::geo::{Angle, Rect, Vec2};

pub struct ShapeContext {
  pub world_bounds: Rect,
}
impl Updatable for Shape {
  type Ctx = ShapeContext;
  fn update(&mut self, dt: f32, ctx: &Self::Ctx) -> bool {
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

    self.base.pos = ctx.world_bounds.clamp_circle(self.base.pos, self.base.bbox.radius);

    if self.is_dead() {
      self.death_timer -= dt;
    }
    self.is_dead()
  }
}

impl Collidable for Shape {
  fn hit(&mut self, damage: f32) {
    if !self.is_dead() {
      self.base.health = (self.base.health - damage).max(0.0);
    }
  }
}

impl CollideWith<Shape> for Shape {
  fn collide(&mut self, shape: &mut Shape) -> Option<(bool, bool)> {
    if self.id == shape.id {
      return None;
    }
    if !self.can_collide() || !shape.can_collide() {
      return None;
    }
    if !self.entity().overlaps(shape.entity()) {
      return None;
    }

    self.bounce_with(shape, 1.0, 0.4);

    Some((false, false))
  }
}
