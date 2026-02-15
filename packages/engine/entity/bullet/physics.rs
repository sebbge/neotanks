use super::Bullet;
use super::base::physics::{Collidable, CollideWith, Physics, Updatable};
use crate::entity::{shape::Shape, tank::Tank};
use crate::types::{MouseInput, geo::Rect};

impl Updatable for Bullet {
  type Ctx = (MouseInput, Rect);
  fn update(&mut self, dt: f32, (i, bounds): &Self::Ctx) -> bool {
    self.data.age += dt;
    self.data.t_hit -= dt;
    if self.is_dead() {
      self.data.t_death -= dt;
    }

    self.modules.retain_mut(|m| m.on_update(&mut self.data, dt, i, bounds).keep());
    self.is_dead() && self.data.age <= self.data.max_age && bounds.contains(self.data.pos) //todo: module
  }
}

impl Collidable for Bullet {
  fn can_collide(&self) -> bool {
    self.t_hit <= 0.0
  }

  fn hit(&mut self, damage: f32) {
    self.t_hit = Self::HIT_TIMER;
    for m in &mut self.modules {
      m.on_hit(&mut self.data, damage);
    }
  }
}

impl CollideWith<Tank> for Bullet {
  fn collide(&mut self, tank: &mut Tank) -> Option<(bool, bool)> {
    if self.owner_id == tank.id {
      return None;
    }
    if !self.can_collide() || !tank.can_collide() {
      return None;
    }
    if !self.entity().overlaps(tank.entity()) {
      return None;
    }

    tank.hit(self.entity().damage.actual());
    self.hit(1.0);

    Some((self.is_dead(), tank.is_dead()))
  }
}

impl CollideWith<Shape> for Bullet {
  fn collide(&mut self, shape: &mut Shape) -> Option<(bool, bool)> {
    if !self.can_collide() || !shape.can_collide() {
      return None;
    }
    if !self.entity().overlaps(shape.entity()) {
      return None;
    }

    let push_force = 64.0;
    let dir = self.entity().vel.normalized();
    let impulse = dir * push_force;
    shape.apply_impulse(impulse);

    shape.hit(self.entity().damage.actual());
    self.hit(1.0);

    Some((self.is_dead(), shape.is_dead()))
  }
}

impl CollideWith<Bullet> for Bullet {
  fn collide(&mut self, bullet: &mut Bullet) -> Option<(bool, bool)> {
    if !self.can_collide() || !bullet.can_collide() {
      return None;
    }
    if !self.entity().overlaps(bullet.entity()) {
      return None;
    }

    self.bounce_with(bullet, 1.0, 0.7);

    Some((self.is_dead(), bullet.is_dead()))
  }
}
