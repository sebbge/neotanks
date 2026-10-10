use super::wire::WireWrite;
use bytes::{Bytes, BytesMut};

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

#[cfg(test)]
mod tests {
  use super::*;
  use engine::meta::rules::Leaderboard;

  #[test]
  fn opcodes_unique() {
    let mut ops = vec![
      <Welcome as Message>::OPCODE,
      Encoder::OPCODE,
      <Death as Message>::OPCODE,
      <Leaderboard as Message>::OPCODE,
      <Pong as Message>::OPCODE,
      <Error as Message>::OPCODE,
    ];
    let n = ops.len();
    ops.sort_unstable();
    ops.dedup();
    assert_eq!(ops.len(), n);
  }
}
