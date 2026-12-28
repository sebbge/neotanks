use super::{Angle, Radians};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Vec2 {
  pub(super) x: f32,
  pub(super) y: f32,
}
impl Vec2 {
  #[inline]
  pub const fn new(x: f32, y: f32) -> Self {
    Self { x, y }
  }
  #[inline]
  pub fn splat(v: f32) -> Self {
    Self::new(v, v)
  }
  pub const ZERO: Vec2 = Vec2::new(0.0, 0.0);

  #[inline]
  pub fn set(&mut self, other: Vec2) {
    *self = other;
  }

  #[inline]
  pub fn scale(&mut self, factor: f32) {
    *self *= factor;
  }

  #[inline]
  pub fn offset(&mut self, delta: Vec2) {
    *self += delta;
  }

  #[inline]
  pub fn length_squared(&self) -> f32 {
    self.x * self.x + self.y * self.y
  }

  #[inline]
  pub fn length(&self) -> f32 {
    self.length_squared().sqrt()
  }

  #[inline]
  pub fn perp(self) -> Self {
    Self { x: -self.y, y: self.x }
  }

  #[inline]
  pub fn angle(self) -> f32 {
    self.y.atan2(self.x)
  }

  #[inline]
  pub fn normalized(self) -> Self {
    let len = self.length_squared().sqrt();
    if len > 0.0 { self / len } else { Self::ZERO }
  }

  #[inline]
  pub fn clamp_length(self, max: f32) -> Self {
    if self.length_squared() > max * max { self.normalized() * max } else { self }
  }

  pub fn from_angle(angle: Angle<Radians>) -> Self {
    let (s, c) = angle.sin_cos();
    Self { x: c, y: s }
  }

  pub fn from_angle_scaled(angle: Angle<Radians>, mag: f32) -> Self {
    Self::from_angle(angle) * mag
  }

  pub fn rotate(&self, angle: Angle<Radians>) -> Self {
    let (s, c) = angle.sin_cos();
    Self { x: self.x * c - self.y * s, y: self.x * s + self.y * c }
  }

  #[inline]
  pub fn distance_squared(self, other: Vec2) -> f32 {
    (self - other).length_squared()
  }

  #[inline]
  pub fn distance(self, other: Vec2) -> f32 {
    (self - other).length()
  }

  #[inline]
  pub fn dot(self, other: Vec2) -> f32 {
    self.x * other.x + self.y * other.y
  }

  #[inline]
  pub fn min(self, other: Self) -> Self {
    Self { x: self.x.min(other.x), y: self.y.min(other.y) }
  }

  #[inline]
  pub fn max(self, other: Self) -> Self {
    Self { x: self.x.max(other.x), y: self.y.max(other.y) }
  }

  #[inline]
  pub fn split(self) -> (f32, f32) {
    (self.x, self.y)
  }
}
impl Default for Vec2 {
  fn default() -> Self {
    Self::ZERO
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
    *self = Self { x: self.x + v.x, y: self.y + v.y };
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
    *self = Self { x: self.x - v.x, y: self.y - v.y };
  }
}

impl Div<f32> for Vec2 {
  type Output = Vec2;
  fn div(self, v: f32) -> Vec2 {
    Vec2::new(self.x / v, self.y / v)
  }
}
impl DivAssign for Vec2 {
  fn div_assign(&mut self, v: Self) {
    *self = Self { x: self.x / v.x, y: self.y / v.y };
  }
}

impl Neg for Vec2 {
  type Output = Self;

  fn neg(self) -> Self::Output {
    Self { x: -self.x, y: -self.y }
  }
}
