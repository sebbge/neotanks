use std::f32::consts::{PI, TAU};
use std::ops::{Add, AddAssign, Deref};

pub type Degrees = f32;
pub type Radians = f32;
#[derive(Clone, Copy)]
pub struct Angle<T: Clone + Copy>(T);
impl Angle<Radians> {
  pub const ZERO: Self = Self(0.0);

  #[inline]
  pub fn radians(radians: f32) -> Self {
    Self(radians)
  }

  pub fn random<R: rand::Rng>(rng: &mut R) -> Self {
    Self(rng.random_range(0.0..TAU))
  }

  #[inline]
  pub fn to_degrees(&self) -> Angle<Degrees> {
    Angle(self.0.to_degrees())
  }

  #[inline]
  pub fn wrap(radians: f32) -> f32 {
    (radians + PI).rem_euclid(TAU) - PI
  }
}
impl Deref for Angle<Radians> {
  type Target = f32;
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl Angle<Degrees> {
  #[inline]
  pub const fn new(degrees: f32) -> Self {
    Self(degrees)
  }

  #[inline]
  pub fn to_radians(&self) -> Angle<Radians> {
    Angle(self.0.to_radians())
  }
}

impl Add for Angle<Radians> {
  type Output = Self;
  fn add(self, rhs: Self) -> Self {
    Angle(self.0 + rhs.0)
  }
}
impl Add<f32> for Angle<Radians> {
  type Output = Self;
  fn add(self, rhs: f32) -> Self {
    Angle(self.0 + rhs)
  }
}

impl AddAssign for Angle<Radians> {
  fn add_assign(&mut self, rhs: Self) {
    self.0 += rhs.0;
  }
}
