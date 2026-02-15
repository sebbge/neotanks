use super::Tank;
use super::base::physics::{Collidable, CollideWith, Physics, Updatable};
use crate::types::geo::Rect;

impl Updatable for Tank {
  type Ctx = Rect;
  fn update(&mut self, dt: f32, bounds: &Self::Ctx) -> bool {
    self.cooldown1 = (self.cooldown1 - dt).max(0.0);
    self.t_shoot = (self.t_shoot - dt).max(0.0);
    self.t_invulnerable = (self.t_invulnerable - dt).max(0.0);
    self.t_hit = (self.t_hit - dt).min(0.0);

    self.data.base.damage.stat_increase(self.stats.body_damage, 1.5);
    self.data.base.max_health.stat_increase(self.stats.max_health, 2.0);

    self.modules.retain_mut(|m| m.on_update(&mut self.data, dt).keep());

    self.pos = bounds.clamp_circle(self.pos, self.bbox.radius + 1.0);
    self.angle = self.data.i_angle;

    for c in &mut self.cannons {
      c.update(dt);
    }
    self.is_dead()
  }
}

impl Collidable for Tank {
  fn can_collide(&self) -> bool {
    self.t_hit <= 0.0
  }

  fn hit(&mut self, damage: f32) {
    if self.t_invulnerable > 0.0 {
      return;
    }
    self.t_hit = Self::HIT_TIMER;
    for m in &mut self.modules {
      m.on_hit(&mut self.data, damage);
    }
  }
}

impl CollideWith<Tank> for Tank {
  fn collide(&mut self, other: &mut Tank) -> Option<(bool, bool)> {
    if self.id == other.id {
      return None;
    }
    if !self.can_collide() || !other.can_collide() {
      return None;
    }
    if !self.entity().overlaps(other.entity()) {
      return None;
    }

    self.bounce_with(other, 1.0, 0.4);

    Some((self.is_dead(), other.is_dead()))
  }
}

use crate::entity::shape::Shape;
impl CollideWith<Shape> for Tank {
  fn collide(&mut self, other: &mut Shape) -> Option<(bool, bool)> {
    if !self.can_collide() || !other.can_collide() {
      return None;
    }
    if !self.entity().overlaps(other.entity()) {
      return None;
    }

    other.hit(self.entity().damage.actual());

    self.bounce_with(other, 0.5, 0.4);

    let self_mass = *self.entity().mass;
    let other_mass = *other.entity().mass;

    let push_factor = if self_mass > other_mass { 1.5 } else { 1.0 };
    let dir = (other.entity().pos - self.entity().pos).normalized();
    let extra_push = dir * 125.0 * push_factor;
    other.apply_impulse(extra_push);

    Some((self.is_dead(), other.is_dead()))
  }
}
