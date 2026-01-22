use crate::types::geo::Vec2;

pub trait Physics {
  fn entity(&self) -> &super::Entity;
  fn entity_mut(&mut self) -> &mut super::Entity;

  #[inline]
  fn apply_impulse(&mut self, impulse: Vec2) {
    let e = self.entity_mut();
    if *e.mass > 0.0 {
      e.vel += impulse * *e.mass;
    }
  }

  fn separate_from<T: Physics>(&mut self, other: &mut T, percent: f32) {
    let e1 = self.entity();
    let e2 = other.entity();

    let delta = e2.pos - e1.pos;
    let dist_sq = delta.length_squared();
    let min_dist = e1.bbox.radius + e2.bbox.radius;

    if dist_sq >= min_dist * min_dist || dist_sq == 0.0 {
      return;
    }

    let dist = dist_sq.sqrt();
    let overlap = min_dist - dist;
    let normal = delta / dist;

    let total_mass = *e1.mass + *e2.mass;
    if total_mass > 0.0 {
      let correction = normal * (overlap * percent);
      let ratio1 = *e1.mass / total_mass;
      let ratio2 = *e2.mass / total_mass;

      self.entity_mut().pos -= correction * ratio1;
      other.entity_mut().pos += correction * ratio2;
    }
  }

  fn bounce<T: Physics>(&self, other: &T, restitution: f32) -> Vec2 {
    let e1 = self.entity();
    let e2 = other.entity();

    let delta = e2.pos - e1.pos;
    let dist_sq = delta.length_squared();

    if dist_sq == 0.0 {
      return Vec2::ZERO;
    }

    let normal = delta / dist_sq.sqrt();
    let rel_vel = e2.vel - e1.vel;
    let vel_along_normal = rel_vel.dot(normal);

    if vel_along_normal > 0.0 {
      return Vec2::ZERO;
    }

    let inv_mass_sum = (*e1.mass + *e2.mass).max(1e-6);

    let j = -(1.0 + restitution) * vel_along_normal / inv_mass_sum;
    normal * j
  }

  fn bounce_with<T: Physics>(&mut self, other: &mut T, restitution: f32, separation: f32) {
    self.separate_from(other, separation);
    let impulse = self.bounce(other, restitution);
    self.apply_impulse(-impulse);
    other.apply_impulse(impulse);
  }
}

pub trait Collidable: Physics {
  fn can_collide(&self) -> bool {
    true
  }
  fn hit(&mut self, damage: f32);
}

pub trait CollideWith<T: Collidable>: Collidable {
  fn collide(&mut self, other: &mut T) -> Option<(bool, bool)>;
}

pub trait Updatable {
  type Ctx;
  fn update(&mut self, dt: f32, ctx: &Self::Ctx) -> bool;
}
