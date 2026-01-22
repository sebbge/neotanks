use super::Tank;
use crate::entity::base::physics::{Collidable, CollideWith, Physics, Updatable};
use crate::types::geo::Rect;

pub struct TankContext {
  pub world_bounds: Rect,
}
impl Updatable for Tank {
  type Ctx = TankContext;
  fn update(&mut self, dt: f32, ctx: &Self::Ctx) -> bool {
    self.cooldown1 = (self.cooldown1 - dt).max(0.0);
    self.t_shoot = (self.t_shoot - dt).max(0.0);
    self.t_invulnerable = (self.t_invulnerable - dt).max(0.0);
    self.t_regen = (self.t_regen - dt).max(0.0);

    self.data.base.damage.stat_increase(self.stats.body_damage, 1.5);
    self.data.base.max_health.stat_increase(self.stats.max_health, 2.0);

    self.data.regen_speed.stat_increase(self.data.stats.health_regen, 2.0);

    if self.data.base.health < self.data.base.max_health.actual() && self.data.t_regen <= 0.0 {
      self.data.base.health =
        (self.data.base.health + self.data.regen_speed.actual() * dt).min(self.data.base.max_health.actual());
    }

    self.behaviors.retain(|b| b.on_update(&mut self.data, dt).keep());

    self.data.base.pos = ctx.world_bounds.clamp_circle(self.data.base.pos, self.data.base.bbox.radius + 1.0);
    self.data.base.angle = self.data.i_angle;

    for c in &mut self.cannons {
      c.update(dt);
    }
    self.is_dead()
  }
}

impl Collidable for Tank {
  fn hit(&mut self, damage: f32) {
    self.t_damage = Self::DAMAGE_COOLDOWN;
    for b in &self.behaviors {
      if !self.is_dead() {
        b.on_damage(&mut self.data, damage);
      }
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

    if self.can_damage() {
      self.hit(other.entity().damage.actual());
    }

    if other.can_damage() {
      other.hit(self.entity().damage.actual());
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

    if self.can_damage() {
      self.hit(other.entity().damage.actual());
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
