use std::ops::{Add, AddAssign, Deref, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

#[derive(Clone, Copy)]
pub struct Vec2 {
  x: f32,
  y: f32,
}
impl Vec2 {
  #[inline]
  pub fn new(x: f32, y: f32) -> Self {
    Self { x, y }
  }
  pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

  #[inline]
  pub fn normalized(&self) -> Self {
    let len2 = self.length_squared();
    if len2 > 0.0 {
      let inv = 1.0 / len2.sqrt();
      *self * inv
    } else {
      Self::ZERO
    }
  }

  #[inline]
  pub fn from_angle(a: f32) -> Self {
    Self { x: a.cos(), y: a.sin() }
  }

  #[inline]
  pub fn from_angle_scaled(angle: f32, magnitude: f32) -> Self {
    let (s, c) = angle.sin_cos();
    Self {
      x: c * magnitude,
      y: s * magnitude,
    }
  }

  #[inline]
  pub fn length(&self) -> f32 {
    (self.x * self.x + self.y * self.y).sqrt()
  }

  #[inline]
  pub fn distance_between(self, other: Vec2) -> f32 {
    (self - other).length()
  }

  #[inline]
  pub fn distance_between_squared(self, other: Vec2) -> f32 {
    (self - other).length_squared()
  }

  #[inline]
  pub fn length_squared(&self) -> f32 {
    self.x * self.x + self.y * self.y
  }

  #[inline]
  pub fn rotate(&self, radians: f32) -> Self {
    let (s, c) = radians.sin_cos();
    Self {
      x: self.x * c - self.y * s,
      y: self.x * s + self.y * c,
    }
  }

  #[inline]
  pub fn split(self) -> (f32, f32) {
    (self.x, self.y)
  }
}

impl Mul<f32> for Vec2 {
  type Output = Vec2;
  fn mul(self, v: f32) -> Vec2 {
    Vec2::new(self.x * v, self.y * v)
  }
}
impl MulAssign<f32> for Vec2 {
  fn mul_assign(&mut self, v: f32) {
    self.x *= v;
    self.y *= v;
  }
}

impl Add for Vec2 {
  type Output = Vec2;
  fn add(self, v: Vec2) -> Vec2 {
    Vec2::new(self.x + v.x, self.y + v.y)
  }
}
impl AddAssign for Vec2 {
  fn add_assign(&mut self, v: Self) {
    *self = Self {
      x: self.x + v.x,
      y: self.y + v.y,
    };
  }
}

impl Sub for Vec2 {
  type Output = Vec2;
  fn sub(self, v: Vec2) -> Vec2 {
    Vec2::new(self.x - v.x, self.y - v.y)
  }
}
impl SubAssign for Vec2 {
  fn sub_assign(&mut self, v: Self) {
    *self = Self {
      x: self.x - v.x,
      y: self.y - v.y,
    };
  }
}

impl Div<f32> for Vec2 {
  type Output = Vec2;
  fn div(self, v: f32) -> Vec2 {
    Vec2::new(self.x / v, self.y / v)
  }
}
impl Div for Vec2 {
  type Output = Vec2;
  fn div(self, v: Vec2) -> Vec2 {
    Vec2::new(self.x / v.x, self.y / v.y)
  }
}
impl DivAssign for Vec2 {
  fn div_assign(&mut self, v: Self) {
    *self = Self {
      x: self.x / v.x,
      y: self.y / v.y,
    };
  }
}

pub type Radius = f32;
pub type Id = u32;
#[derive(Clone)]
pub struct InvMass(f32);
impl InvMass {
  pub fn new(mass: f32) -> Self {
    if mass > 0.0 { Self(1.0 / mass) } else { Self(0.0) }
  }

  #[inline]
  pub fn get(self) -> f32 {
    self.0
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
  pub fn clamp_point(&self, p: Vec2) -> Vec2 {
    Vec2 {
      x: p.x.clamp(self.min.x, self.max.x),
      y: p.y.clamp(self.min.y, self.max.y),
    }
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
  pub fn split(self) -> ((f32, f32), (f32, f32)) {
    (self.min.split(), self.max.split())
  }
}
