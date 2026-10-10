use super::Message;
use crate::protocol::wire::WireWrite;
use bytes::BytesMut;
use engine::meta::rules::Leaderboard;

impl Message for Leaderboard {
  const OPCODE: u8 = 0x04;
  fn write(&self, buf: &mut BytesMut) {
    buf.u16(self.total.min(u16::MAX as u32) as u16);
    buf.u8(self.entries.len().min(255) as u8);
    for e in self.entries.iter().take(255) {
      buf.var_u32(e.id);
      buf.var_u32(e.mid as u32);
      buf.paint(e.paint, false);
      buf.u8(e.level);
      buf.var_u32(e.score);
      buf.str8(&e.name);
    }
  }
}
