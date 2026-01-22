use super::Bullet;
use crate::entity::base::physics::{Collidable, CollideWith, Physics, Updatable};
use crate::entity::{shape::Shape, tank::Tank};
use crate::types::{MouseInput, geo::Rect};

pub struct BulletContext {
  pub i_mouse: MouseInput,
  pub world_bounds: Rect,
}
impl Updatable for Bullet {
  type Ctx = BulletContext;
  fn update(&mut self, dt: f32, ctx: &BulletContext) -> bool {
    self.data.age += dt;
    self.data.hit_lock -= dt;
    if self.health <= 0.0 {
      self.data.death_timer -= dt;
    }

    self.behaviors.retain(|b| b.on_update(&mut self.data, dt, ctx).keep());
    self.is_dead() && self.data.age <= self.data.max_age && ctx.world_bounds.contains(self.data.pos)
  }
}

impl Collidable for Bullet {
  fn can_collide(&self) -> bool {
    self.hit_lock <= 0.0
  }

  fn hit(&mut self, damage: f32) {
    self.hit_lock = Self::HIT_TIMER;
    for b in &self.behaviors {
      b.on_hit(&mut self.data, damage);
    }
  }
}

impl CollideWith<Tank> for Bullet {
  fn collide(&mut self, other: &mut Tank) -> Option<(bool, bool)> {
    if self.owner_id == other.id {
      return None;
    }
    if !self.can_collide() || !other.can_collide() {
      return None;
    }
    if !self.entity().overlaps(other.entity()) {
      return None;
    }

    other.hit(self.entity().damage.actual());
    self.hit(1.0);

    Some((self.is_dead(), other.is_dead()))
  }
}

impl CollideWith<Shape> for Bullet {
  fn collide(&mut self, other: &mut Shape) -> Option<(bool, bool)> {
    if !self.can_collide() || !other.can_collide() {
      return None;
    }
    if !self.entity().overlaps(other.entity()) {
      return None;
    }

    let push_force = 64.0;
    let dir = self.entity().vel.normalized();
    let impulse = dir * push_force;
    other.apply_impulse(impulse);

    other.hit(self.entity().damage.actual());
    self.hit(1.0);

    Some((self.is_dead(), other.is_dead()))
  }
}

impl CollideWith<Bullet> for Bullet {
  fn collide(&mut self, other: &mut Bullet) -> Option<(bool, bool)> {
    if !self.can_collide() || !other.can_collide() {
      return None;
    }
    if !self.entity().overlaps(other.entity()) {
      return None;
    }

    self.bounce_with(other, 1.0, 0.7);

    Some((self.is_dead(), other.is_dead()))
  }
}
