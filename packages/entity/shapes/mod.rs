#[repr(u32)]
#[allow(dead_code)]
pub enum ShapeColor {
  Red = 0xFC7677,
  Orange = 0xFFB36B,
  Yellow = 0xFFE869,
  Green = 0x8FE388,
  LightBlue = 0x7FE3D6,
  Blue = 0x768DFC,
  Purple = 0xB38CFC,
  Pink = 0xF7A1D7,
}

mod square;
pub use square::Square;
mod triangle;
pub use triangle::Triangle;
mod pentagon;
pub use pentagon::Pentagon;
mod hexagon;
pub use hexagon::Hexagon;
