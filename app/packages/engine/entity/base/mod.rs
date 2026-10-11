use crate::{
  types::{Incr, Paint, RPoly, Vec2},
  world::sim::Step,
};

#[non_exhaustive]
pub struct Entity {
  pub id: u32,
  pub serial: u32,
  pub bbox: RPoly,
  pub absorb: f32,
  pub push: f32,

  pub pos: Vec2,
  pub prev_pos: Vec2,
  pub vel: Vec2,
  pub paint: Paint,

  pub health: f32,
  pub max_health: Incr<f32>,
  pub damage: Incr<f32>,
}
impl Entity {
  #[inline]
  pub fn is_dead(&self) -> bool {
    self.health <= 0.001
  }

  #[inline]
  pub fn motion(&self) -> Vec2 {
    self.pos - self.prev_pos
  }

  #[inline]
  pub fn take_damage(&mut self, damage: f32) {
    if !self.is_dead() {
      self.health = (self.health - damage).max(0.0);
    }
  }

  #[inline]
  fn overlaps(&self, other: &Entity) -> bool {
    let d = self.pos - other.pos;
    let min = self.bbox.radius + other.bbox.radius;
    d.length_squared() < min * min
  }

  #[inline]
  pub fn dir_dist_to(&self, target: Vec2) -> (Vec2, f32) {
    let delta = target - self.pos;
    let d2 = delta.length_squared();
    if d2 > 0.0 {
      let dist = d2.sqrt();
      (delta / dist, dist)
    } else {
      (Vec2::new(1.0, 0.0), 0.0)
    }
  }

  #[inline]
  pub fn vel_apply(&mut self, σ: &Step) {
    self.pos += σ.per_s(self.vel);
  }
}

mod physics {
  use crate::types::Vec2;

  pub trait Updatable {
    type Ctx<'a>;
    fn update(&mut self, ctx: &mut Self::Ctx<'_>);
  }

  pub trait Physics {
    fn entity(&self) -> &super::Entity;
    fn entity_mut(&mut self) -> &mut super::Entity;
    fn push(&mut self, impulse: Vec2) {
      self.entity_mut().vel += impulse;
    }

    fn hit(&mut self, damage: f32) {
      self.entity_mut().health -= damage;
    }

    fn knockback(&mut self, other: &mut impl Physics) {
      let (dir, _dist) = self.entity().dir_dist_to(other.entity().pos);
      let kb_self = self.entity().absorb * other.entity().push;
      let kb_other = other.entity().absorb * self.entity().push;

      self.push(-dir * kb_self);
      other.push(dir * kb_other);
    }

    fn brace(&mut self, other: &mut impl Physics) {
      let (dir, dist) = self.entity().dir_dist_to(other.entity().pos);
      let overlap = self.entity().bbox.radius + other.entity().bbox.radius - dist;
      if overlap <= 0.0 {
        return;
      }
      let shift = dir * (overlap * 0.5);
      self.entity_mut().pos -= shift;
      other.entity_mut().pos += shift;

      let closing = (self.entity().vel - other.entity().vel).dot(dir);
      if closing > 0.0 {
        let cancel = dir * (closing * 0.5);
        self.entity_mut().vel -= cancel;
        other.entity_mut().vel += cancel;
      }
    }

    fn damage(&mut self, other: &mut impl Physics, to_self: f32, to_other: f32) {
      let d_to_self = other.entity().damage.actual() * to_self;
      let d_to_other = self.entity().damage.actual() * to_other;
      let self_hp = self.entity().health;
      let other_hp = other.entity().health;

      if d_to_self > 0.0 && d_to_other > 0.0 {
        let ratio = (1.0 - self_hp / d_to_self).max(1.0 - other_hp / d_to_other);
        let f = (1.0 - ratio).clamp(0.0, 1.0);

        self.hit(d_to_self * f);
        other.hit(d_to_other * f);
      }
    }
  }

  pub trait CollideWith<T: Physics>: Physics {
    const PAIR_DMG_FACTOR: f32 = 1.0;

    fn collide(&mut self, other: &mut T) -> Option<(bool, bool)> {
      self.collide_scaled(other, 1.0)
    }

    fn collide_scaled(&mut self, other: &mut T, outgoing: f32) -> Option<(bool, bool)> {
      if self.entity().is_dead() || other.entity().is_dead() {
        return None;
      }
      if !self.entity().overlaps(other.entity()) {
        return None;
      }

      self.knockback(other);
      self.damage(other, Self::PAIR_DMG_FACTOR, Self::PAIR_DMG_FACTOR * outgoing);

      Some((self.entity().is_dead(), other.entity().is_dead()))
    }

    fn touching(&self, other: &T) -> bool {
      !self.entity().is_dead() && !other.entity().is_dead() && self.entity().overlaps(other.entity())
    }

    fn separate(&mut self, other: &mut T) -> bool {
      let touching = self.touching(other);
      if touching {
        self.knockback(other);
      }
      touching
    }
  }
}
pub use physics::*;

mod module;
pub use module::*;
