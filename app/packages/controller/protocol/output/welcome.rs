use super::Message;
use crate::protocol::{quant::Quant, wire::WireWrite};
use bytes::{Bytes, BytesMut};
use engine::types::{IPoly, Rect};
use engine::world::World;

pub struct WorldInfo(Bytes);
impl WorldInfo {
  pub fn new(tick_rate: u8, world: &World) -> Self {
    let mode = world.mode();
    let bounds = *world.bounds();
    let defs = world.defs();
    let bases = world.bases();
    let mut buf = BytesMut::with_capacity(4096);
    buf.u8(tick_rate);
    buf.str8(mode.name);
    buf.f32(mode.rules.regen_delay);
    Self::rect(&mut buf, bounds);

    let levels = mode.rules.levels;

    buf.u8(levels.len().min(255) as u8);
    for &xp in levels.iter().take(255) {
      buf.var_u32(xp);
    }

    buf.u8(bases.len().min(255) as u8);
    for base in bases.iter().take(255) {
      buf.opt_u8(base.team);
      Self::rect(&mut buf, base.area);
    }

    buf.u8(defs.len().min(255) as u8);
    for def in defs.iter().take(255) {
      buf.u16(def.mid);
      buf.str8(def.name);
      buf.str8(def.class.map_or("", |c| c.name));
      buf.u24(def.class.map_or(0, |c| c.rgb));
      buf.u8(def.tags.len().min(255) as u8);
      for tag in def.tags.iter().take(255) {
        buf.str8(tag);
      }

      buf.u8(def.to.len().min(255) as u8);
      for evo in def.to.iter().take(255) {
        buf.u16(evo.mid);
        buf.u8(evo.level.min(255) as u8);
      }

      buf.f32(def.bbox.radius);
      buf.u8(def.bbox.sides.unwrap_or_default());
      buf.f32(def.bbox.angle);
      buf.u8(def.bbox.star as u8);

      buf.u8(def.cannons.len().min(255) as u8);
      for c in def.cannons.iter().take(255) {
        let (dist_x, dist_y) = c.dist.split();
        buf.f32(dist_x);
        buf.f32(dist_y);
        buf.f32(*c.angle_offset);
        Self::poly(&mut buf, &c.bbox);
        buf.f32(c.retract);
        buf.opt_u8(c.turret);
        buf.u8(c.parts.len().min(255) as u8);
        for p in c.parts.iter().take(255) {
          let (ox, oy) = p.offset.split();
          buf.f32(ox);
          buf.f32(oy);
          Self::poly(&mut buf, &p.bbox);
        }
      }

      buf.u8(def.turrets.len().min(255) as u8);
      for t in def.turrets.iter().take(255) {
        let (ox, oy) = t.offset.split();
        buf.f32(ox);
        buf.f32(oy);
        buf.f32(t.radius);
      }
    }

    Self(buf.freeze())
  }

  fn rect(buf: &mut BytesMut, rect: Rect) {
    let (min, max) = rect.split();
    for v in [Quant::vec(min), Quant::vec(max)].into_iter().flatten() {
      buf.var_i32(v);
    }
  }

  fn poly(buf: &mut BytesMut, poly: &IPoly) {
    buf.f32(poly.radius);
    buf.u8(poly.vertices().len() as u8);
    for v in poly.vertices() {
      let (vx, vy) = v.split();
      buf.f32(vx);
      buf.f32(vy);
    }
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
