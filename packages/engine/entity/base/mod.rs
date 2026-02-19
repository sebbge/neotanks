use crate::types::{Incr, RPoly, Vec2};

#[non_exhaustive]
pub struct Entity {
  pub id: u32,
  pub bbox: RPoly,
  pub(crate) absorb: f32,
  pub(crate) push: f32,

  pub pos: Vec2,
  pub vel: Vec2,
  pub color: u32,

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
  pub fn vel_apply(&mut self, dt: f32) {
    self.pos += self.vel * dt;
  }
}

mod physics {

  use crate::types::Vec2;

  const REF_TPS: f32 = 25.0;
  const COORD_SCALE: f32 = 24.0 / 50.0;
  pub const KB_SCALE: f32 = REF_TPS * COORD_SCALE;

  pub trait Updatable {
    type Ctx;
    fn update(&mut self, dt: f32, ctx: &Self::Ctx);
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
      // KB_SCALE = REF_TPS*coord_scale, converting from u/tick to u/s
      let (dir, _dist) = self.entity().dir_dist_to(other.entity().pos);
      let kb_self = self.entity().absorb * other.entity().push * KB_SCALE;
      let kb_other = other.entity().absorb * self.entity().push * KB_SCALE;

      self.push(-dir * kb_self);
      other.push(dir * kb_other);
    }

    fn damage(&mut self, other: &mut impl Physics, pair_factor: f32, dt: f32) {
      if pair_factor > 0.0 {
        // HP-based, dt*REF_TPS for tickrate independence
        let dmg_scale = dt * REF_TPS;
        let d_to_self = other.entity().damage.actual() * pair_factor;
        let d_to_other = self.entity().damage.actual() * pair_factor;
        let self_hp = self.entity().health;
        let other_hp = other.entity().health;

        if d_to_self > 0.0 && d_to_other > 0.0 {
          let ratio = (1.0 - self_hp / d_to_self).max(1.0 - other_hp / d_to_other);
          let f = (1.0 - ratio).clamp(0.0, 1.0);

          self.hit(d_to_self * dmg_scale * f);
          other.hit(d_to_other * dmg_scale * f);
        }
      }
    }
  }

  pub trait CollideWith<T: Physics>: Physics {
    const PAIR_DMG_FACTOR: f32 = 1.0;
    fn collide(&mut self, other: &mut T, dt: f32) -> Option<(bool, bool)> {
      if self.entity().id == other.entity().id {
        return None;
      }
      if self.entity().is_dead() || other.entity().is_dead() {
        return None;
      }
      if !self.entity().overlaps(other.entity()) {
        return None;
      }

      self.knockback(other);
      self.damage(other, Self::PAIR_DMG_FACTOR, dt);

      Some((self.entity().is_dead(), other.entity().is_dead()))
    }
  }
}
pub use physics::*;

mod module;
pub use module::*;
