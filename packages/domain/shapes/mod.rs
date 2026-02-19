use crate::common::mods::*;
use engine::meta::shape_factory::*;
mod mods;
use mods::*;

// ============================ //
/// # classifications
mod pacific;
pub use pacific::*;
mod hostile;
pub use hostile::*;

// ============================ //
/// # utils
#[repr(u32)]
#[allow(dead_code)]
enum ShapeColor {
  Red = 0xFC7677,
  Orange = 0xFFB36B,
  Yellow = 0xFFE869,
  Green = 0x8FE388,
  LightBlue = 0x7FE3D6,
  Blue = 0x768DFC,
  Purple = 0xB38CFC,
  Pink = 0xF7A1D7,
}
