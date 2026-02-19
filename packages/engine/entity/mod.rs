mod base;
pub use base::*;

pub mod bullet;
pub mod shape;
pub mod tank;

pub use bullet::Bullet;
pub use shape::Shape;
pub use tank::Tank;

// derefs
use std::ops::{Deref, DerefMut};
impl Deref for tank::TankData {
  type Target = Entity;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for tank::TankData {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}
impl Deref for Tank {
  type Target = tank::TankData;
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}
impl DerefMut for Tank {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}

impl Deref for bullet::BulletData {
  type Target = Entity;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for bullet::BulletData {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}
impl Deref for Bullet {
  type Target = bullet::BulletData;
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}
impl DerefMut for Bullet {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}

impl Deref for shape::ShapeData {
  type Target = Entity;
  fn deref(&self) -> &Self::Target {
    &self.base
  }
}
impl DerefMut for shape::ShapeData {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.base
  }
}
impl Deref for Shape {
  type Target = shape::ShapeData;
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}
impl DerefMut for Shape {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}

//

impl Physics for Tank {
  #[inline]
  fn entity(&self) -> &Entity {
    &self.data.base
  }
  #[inline]
  fn entity_mut(&mut self) -> &mut Entity {
    &mut self.data.base
  }
}

impl Physics for Bullet {
  #[inline]
  fn entity(&self) -> &Entity {
    &self.data.base
  }
  #[inline]
  fn entity_mut(&mut self) -> &mut Entity {
    &mut self.data.base
  }
}

impl Physics for Shape {
  #[inline]
  fn entity(&self) -> &Entity {
    &self.data.base
  }
  #[inline]
  fn entity_mut(&mut self) -> &mut Entity {
    &mut self.data.base
  }
}
