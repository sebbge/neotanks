use super::Vec2;
use std::f32::consts::FRAC_1_SQRT_2;

#[derive(Clone)]
#[non_exhaustive]
pub struct RPoly {
  pub radius: f32,
  pub sides: Option<u8>,
  pub angle: f32,
  pub star: bool,
}
impl RPoly {
  pub const fn polygon(radius: f32, sides: u8) -> Self {
    assert!(sides >= 3, "a polygon must have at least three sides");
    Self { radius, sides: Some(sides), angle: 0.0, star: false }
  }

  pub const fn circle(radius: f32) -> Self {
    Self { radius, sides: None, angle: 0.0, star: false }
  }

  pub const fn triangle(side: f32) -> Self {
    Self::polygon(side * FRAC_1_SQRT_2, 3)
  }

  pub const fn square(side: f32) -> Self {
    Self::polygon(side * FRAC_1_SQRT_2, 4)
  }

  pub const fn pentagon(side: f32) -> Self {
    Self::polygon(side * FRAC_1_SQRT_2, 5)
  }

  pub const fn hexagon(side: f32) -> Self {
    Self::polygon(side * FRAC_1_SQRT_2, 6)
  }

  pub const fn starred(mut self) -> Self {
    self.star = true;
    self
  }
}

#[derive(Clone)]
pub struct IPoly {
  pub radius: f32,
  verts: [Vec2; IPoly::MAX_VERTICES],
  len: u8,
}
impl IPoly {
  const MAX_VERTICES: usize = 8;
  const RECT_HALF_WIDTH: f32 = 0.43;
  const STAR_INNER: f32 = 0.45;

  const fn new(radius: f32, vertices: &[Vec2]) -> Self {
    assert!(vertices.len() >= 3, "a polygon must have at least three vertices");
    assert!(vertices.len() <= Self::MAX_VERTICES, "too many vertices");
    let mut verts = [Vec2::ZERO; Self::MAX_VERTICES];
    let mut i = 0;
    while i < vertices.len() {
      verts[i] = vertices[i];
      i += 1;
    }
    Self { radius, verts, len: vertices.len() as u8 }
  }

  #[inline]
  pub fn vertices(&self) -> &[Vec2] {
    &self.verts[..self.len as usize]
  }

  pub fn half_width(&self) -> f32 {
    let back = self.vertices().iter().fold(f32::MAX, |x, v| x.min(v.x));
    self.radius * self.vertices().iter().filter(|v| v.x <= back + 1e-4).fold(0.0_f32, |w, v| w.max(v.y.abs()))
  }

  pub const fn rectangle(radius: f32) -> Self {
    Self::trapezoid(radius * 2.0, radius * 2.0 * Self::RECT_HALF_WIDTH, radius * 2.0 * Self::RECT_HALF_WIDTH)
  }

  pub const fn barrel(length: f32, width: f32) -> Self {
    Self::trapezoid(length, width, width)
  }

  pub const fn trapezoid(length: f32, back: f32, front: f32) -> Self {
    let (b, f) = (back / length, front / length);
    Self::new(length / 2.0, &[Vec2::new(-1.0, -b), Vec2::new(1.0, -f), Vec2::new(1.0, f), Vec2::new(-1.0, b)])
  }

  pub const fn star(radius: f32) -> Self {
    let k = Self::STAR_INNER;
    Self::new(
      radius,
      &[
        Vec2::new(0.0, -1.0),
        Vec2::new(k, -k),
        Vec2::new(1.0, 0.0),
        Vec2::new(k, k),
        Vec2::new(0.0, 1.0),
        Vec2::new(-k, k),
        Vec2::new(-1.0, 0.0),
        Vec2::new(-k, -k),
      ],
    )
  }
}

#[derive(Clone, Copy)]
pub struct Rect {
  min: Vec2,
  max: Vec2,
}
impl Rect {
  #[inline]
  pub const fn new(min: Vec2, max: Vec2) -> Self {
    Self { min, max }
  }

  #[inline]
  pub fn square(size: f32) -> Self {
    let h = size / 2.0;
    Self { min: Vec2::new(-h, -h), max: Vec2::new(h, h) }
  }

  #[inline]
  pub fn squarec(center: Vec2, size: f32) -> Self {
    let half = Vec2::splat(size * 0.5);
    Self { min: center - half, max: center + half }
  }

  #[inline]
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

  pub fn random_point<R: rand::Rng>(&self, rng: &mut R, margin: f32) -> Vec2 {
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
  pub fn shrink(&self, amount: f32) -> Rect {
    Rect::new(self.min + Vec2::splat(amount), self.max - Vec2::splat(amount))
  }

  #[inline]
  pub fn overlaps_circle(&self, center: Vec2, radius: f32) -> bool {
    center.x + radius > self.min.x
      && center.x - radius < self.max.x
      && center.y + radius > self.min.y
      && center.y - radius < self.max.y
  }

  #[inline]
  pub fn split(self) -> (Vec2, Vec2) {
    (self.min, self.max)
  }
}
