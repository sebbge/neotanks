use super::wire::WireWrite;
use bytes::{Bytes, BytesMut};
use engine::meta::rules::Base;
use engine::types::Paint;

mod death;
mod leaderboard;
mod snapshot;
mod welcome;
pub use death::Death;
pub use snapshot::{ClientView, Encoder, Viewpoint};
pub use welcome::{Welcome, WorldInfo};

pub trait Message {
  const OPCODE: u8;
  fn write(&self, buf: &mut BytesMut);

  fn encode(&self) -> Bytes {
    let mut buf = BytesMut::new();
    buf.u8(Self::OPCODE);
    self.write(&mut buf);
    buf.freeze()
  }
}

pub struct Pong {
  pub tps: u16,
  pub tick: u32,
}
impl Message for Pong {
  const OPCODE: u8 = 0x05;
  fn write(&self, buf: &mut BytesMut) {
    buf.u16(self.tps);
    buf.u16(self.tick as u16);
  }
}

pub struct Error<'a> {
  pub message: &'a str,
}
impl Message for Error<'_> {
  const OPCODE: u8 = 0x06;
  fn write(&self, buf: &mut BytesMut) {
    buf.str_var(self.message);
  }
}

pub struct Bases<'a>(pub &'a [Base]);
impl Message for Bases<'_> {
  const OPCODE: u8 = 0x07;
  fn write(&self, buf: &mut BytesMut) {
    buf.u8(self.0.len().min(255) as u8);
    for base in self.0.iter().take(255) {
      buf.opt_u8(base.team);
    }
  }
}

pub struct Notify<'a> {
  pub text: &'a str,
  pub paint: Paint,
  pub duration: f32,
}
impl Notify<'_> {
  pub const PINNED: f32 = -1.0;
}
impl Message for Notify<'_> {
  const OPCODE: u8 = 0x08;
  fn write(&self, buf: &mut BytesMut) {
    buf.paint(self.paint, false);
    buf.f32(self.duration);
    buf.str_var(self.text);
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::protocol::wire::Reader;
  use engine::meta::rules::Leaderboard;
  use engine::types::{Rect, Vec2};

  #[test]
  fn opcodes_unique() {
    let mut ops = vec![
      <Welcome as Message>::OPCODE,
      Encoder::OPCODE,
      <Death as Message>::OPCODE,
      <Leaderboard as Message>::OPCODE,
      <Pong as Message>::OPCODE,
      <Error as Message>::OPCODE,
      <Bases as Message>::OPCODE,
      <Notify as Message>::OPCODE,
    ];
    let n = ops.len();
    ops.sort_unstable();
    ops.dedup();
    assert_eq!(ops.len(), n);
  }

  #[test]
  fn bases_encoding() {
    let area = Rect::new(Vec2::ZERO, Vec2::splat(10.0));
    let bases = [Base::home(1, "home", area), Base::zone("zone", area)];
    assert_eq!(&Bases(&bases).encode()[..], &[<Bases as Message>::OPCODE, 2, 1, u8::MAX]);
  }

  #[test]
  fn notify_roundtrip() {
    let text = "The NW Dominator is being contested";
    let data = Notify { text, paint: Paint::Rgb(0xC0C0C0), duration: 7.5 }.encode();
    let mut r = Reader::new(&data);
    assert_eq!(r.u8(), Some(<Notify as Message>::OPCODE));
    assert_eq!(r.paint(), Some(Paint::Rgb(0xC0C0C0)));
    assert_eq!(r.f32(), Some(7.5));
    assert_eq!(r.str_var(), Some(text));
    assert!(r.is_empty());
  }
}
