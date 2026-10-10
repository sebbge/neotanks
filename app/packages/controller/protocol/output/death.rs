use super::Message;
use crate::protocol::wire::WireWrite;
use bytes::BytesMut;

pub struct Death<'a> {
  pub level: u8,
  pub score: u32,
  pub kills: u32,
  pub victim_name: &'a str,
  pub killer_name: &'a str,
}
impl Message for Death<'_> {
  const OPCODE: u8 = 0x03;
  fn write(&self, buf: &mut BytesMut) {
    buf.u8(self.level);
    buf.var_u32(self.score);
    buf.var_u32(self.kills);
    buf.str8(self.victim_name);
    buf.str8(self.killer_name);
  }
}
