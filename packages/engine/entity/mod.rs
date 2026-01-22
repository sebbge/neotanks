pub mod base;

pub mod shape;
pub mod tank;
pub use tank::bullet;

// derefs
use std::ops::{Deref, DerefMut};

impl Deref for tank::TankData {
  type Target = base::Entity;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for tank::TankData {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}
impl Deref for tank::Tank {
  type Target = tank::TankData;
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}
impl DerefMut for tank::Tank {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}

impl Deref for bullet::BulletData {
  type Target = base::Entity;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for bullet::BulletData {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}
impl Deref for bullet::Bullet {
  type Target = bullet::BulletData;
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}
impl DerefMut for bullet::Bullet {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}

impl Deref for shape::ShapeData {
  type Target = base::Entity;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for shape::ShapeData {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}
impl Deref for shape::Shape {
  type Target = shape::ShapeData;
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}
impl DerefMut for shape::Shape {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}

//
use base::physics::Physics;

impl Physics for tank::Tank {
  #[inline]
  fn entity(&self) -> &base::Entity {
    &self.data.base
  }
  #[inline]
  fn entity_mut(&mut self) -> &mut base::Entity {
    &mut self.data.base
  }
}

impl Physics for bullet::Bullet {
  #[inline]
  fn entity(&self) -> &base::Entity {
    &self.data.base
  }
  #[inline]
  fn entity_mut(&mut self) -> &mut base::Entity {
    &mut self.data.base
  }
}

impl Physics for shape::Shape {
  #[inline]
  fn entity(&self) -> &base::Entity {
    &self.data.base
  }
  #[inline]
  fn entity_mut(&mut self) -> &mut base::Entity {
    &mut self.data.base
  }
}
