#[repr(u8)]
pub enum TankUpdate {
  Pos = 0,
  Angle = 1,
  Health = 2,
  Stats = 3,
  Static = 4,
}

#[repr(u8)]
pub enum BulletUpdate {
  Pos,
  Angle,
  Static,
}

#[repr(u8)]
pub enum ShapeUpdate {
  Pos,
  Angle,
  Health,
  Static,
}

#[inline]
pub fn set_bit(set: &mut u8, u: u8) {
  *set |= 1 << u;
}

pub fn approx_changed(a: f32, b: f32) -> bool {
  (a - b).abs() > 0.01
}
