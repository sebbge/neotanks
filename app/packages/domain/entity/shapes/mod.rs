use super::common::mods::*;
use engine::meta::shape_factory::*;
mod mods;
use mods::*;

// ============================ //
// # classifications
mod pacific;
pub use pacific::*;
mod hostile;
pub use hostile::*;

// ============================ //
// # utils
#[repr(u32)]
#[allow(dead_code)]
enum ShapeColor {
  Red = 0xFC7677,
  RedOrange = 0xFD9171,
  Orange = 0xFFB36B,
  OrangeYellow = 0xFFCE6A,
  Yellow = 0xFFE869,
  YellowGreen = 0xC8E878,
  Green = 0x8FE388,
  GreenBlue = 0x7FE3D6,
  Blue = 0x768DFC,
  BluePurple = 0x958EFC,
  Purple = 0xB38CFC,
  PurplePink = 0xD596ED,
  Pink = 0xF7A1D7,
  PinkRed = 0xFA8CB0,
  Crasher = 0xF177DD,
}
