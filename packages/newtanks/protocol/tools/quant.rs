use std::f32::consts::{PI, TAU};

pub struct Quant;
impl Quant {
  pub const POS_SCALE: f32 = 64.0;

  #[inline]
  fn normalize_pi(mut a: f32) -> f32 {
    a %= TAU;
    if a <= -PI {
      a += TAU;
    } else if a > PI {
      a -= TAU;
    }
    a
  }

  #[inline]
  pub fn pos_i32(v: f32) -> i32 {
    (v * Self::POS_SCALE).round() as i32
  }

  #[inline]
  pub fn angle_u16(angle: f32) -> u16 {
    let a = Self::normalize_pi(angle);
    let t = (a + PI) / TAU;
    (t * 65535.0).round().clamp(0.0, 65535.0) as u16
  }

  #[inline]
  pub fn deq_angle_u16(q: u16) -> f32 {
    (q as f32 / 65535.0) * TAU - PI
  }
}
