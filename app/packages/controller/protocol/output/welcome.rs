use super::Message;
use crate::protocol::{quant::Quant, wire::WireWrite};
use bytes::{Bytes, BytesMut};
use engine::entity::tank::XP_PER_LEVEL;
use engine::world::WorldManager;

pub struct WorldInfo(Bytes);
impl WorldInfo {
  pub fn new(tick_rate: u8, world: &WorldManager) -> Self {
    let mut buf = BytesMut::with_capacity(4096);
    buf.u8(tick_rate);

    let (min, max) = world.bounds().split();
    for v in [Quant::vec(min), Quant::vec(max)].into_iter().flatten() {
      buf.var_i32(v);
    }

    buf.u8(XP_PER_LEVEL.len() as u8);
    for xp in XP_PER_LEVEL {
      buf.var_u32(xp);
    }

    let defs = world.defs();
    buf.u8(defs.len().min(255) as u8);
    for def in defs.iter().take(255) {
      buf.u16(def.mid);

      buf.u8(def.to.len().min(255) as u8);
      for evo in def.to.iter().take(255) {
        buf.u16(evo.mid);
        buf.u8(evo.level.min(255) as u8);
      }

      buf.f32(def.bbox.radius);
      buf.u8(def.bbox.sides.unwrap_or_default());

      buf.u8(def.cannons.len().min(255) as u8);
      for c in def.cannons.iter().take(255) {
        let (dist_x, dist_y) = c.dist.split();
        buf.f32(dist_x);
        buf.f32(dist_y);
        buf.f32(*c.angle_offset);
        buf.f32(c.bbox.radius);
        buf.u8(c.bbox.vertices.len().min(255) as u8);
        for v in c.bbox.vertices.iter().take(255) {
          let (vx, vy) = v.split();
          buf.f32(vx);
          buf.f32(vy);
        }
        buf.f32(c.retract);
      }
    }

    Self(buf.freeze())
  }
}

pub struct Welcome<'a> {
  pub player_id: u32,
  pub world: &'a WorldInfo,
}
impl Message for Welcome<'_> {
  const OPCODE: u8 = 0x01;
  fn write(&self, buf: &mut BytesMut) {
    buf.var_u32(self.player_id);
    buf.extend_from_slice(&self.world.0);
  }
}
