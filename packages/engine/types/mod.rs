use std::ops::Deref;

mod vec2;
pub use vec2::Vec2;

pub type Radius = f32;
pub type Angle = f32;
pub type Id = u32;
pub type Xp = u32;

#[derive(Default)]
pub struct InvMass(f32);
impl InvMass {
  pub fn new(mass: f32) -> Self {
    if mass > 0.0 { Self(1.0 / mass) } else { Self(0.0) }
  }
}
impl Deref for InvMass {
  type Target = f32;
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

#[derive(Clone, Copy)]
pub struct Rect {
  min: Vec2,
  max: Vec2,
}
impl Rect {
  #[inline]
  #[allow(unused)]
  pub fn new(min: Vec2, max: Vec2) -> Self {
    Self { min, max }
  }

  #[inline]
  pub fn square(size: f32) -> Self {
    let h = size / 2.0;
    Self {
      min: Vec2::new(-h, -h),
      max: Vec2::new(h, h),
    }
  }

  #[inline]
  pub fn squarec(center: Vec2, size: f32) -> Self {
    let half = Vec2::splat(size * 0.5);
    Self {
      min: center - half,
      max: center + half,
    }
  }

  pub fn center(&self) -> Vec2 {
    (self.min + self.max) * 0.5
  }

  #[inline]
  pub fn width(&self) -> f32 {
    self.max.x - self.min.x
  }

  #[inline]
  pub fn height(&self) -> f32 {
    self.max.y - self.min.y
  }

  #[inline]
  pub fn area(&self) -> f32 {
    self.width() * self.height()
  }

  #[inline]
  pub fn contains(&self, p: Vec2) -> bool {
    p.x > self.min.x && p.x < self.max.x && p.y > self.min.y && p.y < self.max.y
  }

  #[inline]
  pub fn clamp_circle(&self, center: Vec2, radius: f32) -> Vec2 {
    Vec2 {
      x: center.x.clamp(self.min.x + radius, self.max.x - radius),
      y: center.y.clamp(self.min.y + radius, self.max.y - radius),
    }
  }

  #[inline]
  pub fn random_point<R: rand::Rng + ?Sized>(&self, rng: &mut R, margin: f32) -> Vec2 {
    let min_x = self.min.x + margin;
    let max_x = self.max.x - margin;
    let min_y = self.min.y + margin;
    let max_y = self.max.y - margin;

    if min_x >= max_x || min_y >= max_y {
      return self.center();
    }

    Vec2::new(rng.random_range(min_x..max_x), rng.random_range(min_y..max_y))
  }

  #[inline]
  pub fn split(self) -> (Vec2, Vec2) {
    (self.min, self.max)
  }
}
