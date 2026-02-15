use super::Shape;
use crate::entity::base::physics::{Collidable, CollideWith, Physics, Updatable};
use crate::types::geo::Rect;

impl Updatable for Shape {
  type Ctx = Rect;
  fn update(&mut self, dt: f32, bounds: &Self::Ctx) -> bool {
    self.data.t_hit = (self.data.t_hit - dt).min(0.0);

    self.modules.retain_mut(|m| m.on_update(&mut self.data, dt, bounds).keep());

    let friction = 3.0;
    self.base.vel *= 1.0 / (1.0 + friction * dt);

    self.base.pos = bounds.clamp_circle(self.base.pos, self.base.bbox.radius);

    if self.is_dead() {
      self.t_death -= dt;
    }
    self.is_dead()
  }
}

impl Collidable for Shape {
  fn can_collide(&self) -> bool {
    self.t_death > 0.0 && self.data.t_hit <= 0.0
  }
  fn hit(&mut self, damage: f32) {
    self.data.t_hit = Shape::HIT_TIMER;
    for m in &mut self.modules {
      m.on_hit(&mut self.data, damage);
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
