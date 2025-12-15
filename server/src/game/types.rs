use std::ops::{Add, AddAssign, Mul, MulAssign, Sub};

#[derive(Clone, Copy)]
pub struct Vec2 {
  pub x: f32,
  pub y: f32,
}
impl Vec2 {
  pub fn new(x: f32, y: f32) -> Self {
    Self { x, y }
  }
  pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

  pub fn normalized(&self) -> Self {
    let len = self.length();
    if len == 0.0 {
      Self::ZERO
    } else {
      Self {
        x: self.x / len,
        y: self.y / len,
      }
    }
  }

  pub fn length(&self) -> f32 {
    (self.x * self.x + self.y * self.y).sqrt()
  }

  pub fn length_squared(&self) -> f32 {
    self.x * self.x + self.y * self.y
  }

  pub fn from_angle(a: f32) -> Self {
    Self { x: a.cos(), y: a.sin() }
  }
  pub fn rotate(&self, radians: f32) -> Self {
    let (s, c) = radians.sin_cos();
    Self {
      x: self.x * c - self.y * s,
      y: self.x * s + self.y * c,
    }
  }
}

impl Mul<f32> for Vec2 {
  type Output = Vec2;
  fn mul(self, r: f32) -> Vec2 {
    Vec2::new(self.x * r, self.y * r)
  }
}
impl MulAssign<f32> for Vec2 {
  fn mul_assign(&mut self, m: f32) {
    self.x *= m;
    self.y *= m;
  }
}

impl Add for Vec2 {
  type Output = Vec2;
  fn add(self, r: Vec2) -> Vec2 {
    Vec2::new(self.x + r.x, self.y + r.y)
  }
}
impl AddAssign for Vec2 {
  fn add_assign(&mut self, other: Self) {
    *self = Self {
      x: self.x + other.x,
      y: self.y + other.y,
    };
  }
}

impl Sub for Vec2 {
  type Output = Vec2;
  fn sub(self, r: Vec2) -> Vec2 {
    Vec2::new(self.x - r.x, self.y - r.y)
  }
}
