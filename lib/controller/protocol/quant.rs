use engine::types::{Angle, Vec2};
use std::f32::consts::TAU;

pub struct Quant;
impl Quant {
  const POS_SCALE: f32 = 8.0;
  const ANGLE_SCALE: f32 = 65536.0;
  const DIRECTION_SCALE: f32 = 256.0;
  const RADIUS_SCALE: f32 = 8.0;
  const FOV_SCALE: f32 = 10000.0;

  #[inline]
  pub fn pos(v: f32) -> i32 {
    (v * Self::POS_SCALE).round() as i32
  }

  #[inline]
  pub fn vec(v: Vec2) -> [i32; 2] {
    let (x, y) = v.split();
    [Self::pos(x), Self::pos(y)]
  }

  #[inline]
  pub fn angle(radians: f32) -> u16 {
    ((radians / TAU).rem_euclid(1.0) * Self::ANGLE_SCALE).round() as u32 as u16
  }

  #[inline]
  pub fn direction(v: u8) -> Vec2 {
    Vec2::from_angle(Angle::radians(v as f32 / Self::DIRECTION_SCALE * TAU))
  }

  #[inline]
  pub fn angular(radians_per_tick: f32) -> i32 {
    (radians_per_tick / TAU * Self::ANGLE_SCALE).round() as i32
  }

  #[inline]
  pub fn health(health: f32, max: f32) -> u8 {
    if max <= 0.0 {
      return 0;
    }
    ((health / max).clamp(0.0, 1.0) * 255.0).round() as u8
  }

  #[inline]
  pub fn radius(r: f32) -> u32 {
    (r * Self::RADIUS_SCALE).round().max(0.0) as u32
  }

  #[inline]
  pub fn fov(f: f32) -> u32 {
    (f * Self::FOV_SCALE).round().max(0.0) as u32
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::f32::consts::PI;

  #[test]
  fn quant_edges() {
    assert_eq!(Quant::angle(0.0), Quant::angle(TAU));
    assert_eq!(Quant::angle(PI), Quant::angle(-PI));
    assert_eq!(Quant::angle(-PI / 2.0), Quant::angle(3.0 * PI / 2.0));
    assert_eq!(Quant::health(50.0, 50.0), u8::MAX);
    assert_eq!(Quant::health(80.0, 50.0), u8::MAX);
    assert_eq!(Quant::health(0.0, 50.0), 0);
    assert_eq!(Quant::health(10.0, 0.0), 0);
  }

  #[test]
  fn direction_keeps_its_angle() {
    for v in 0..=u8::MAX {
      let angle = Quant::angle(Quant::direction(v).angle());
      let error = angle.wrapping_sub((v as u16) << 8) as i16;
      assert!(error.abs() <= 1, "direction {v} became {angle}");
    }
  }
}
