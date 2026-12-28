use crate::protocol::{quant::Quant, wire::WireWrite};
use bytes::{Bytes, BytesMut};
use engine::entity::{Bullet, Shape, Tank};
use engine::types::{Rect, Vec2};
use engine::world::{GridEntity, View, Visible, World};

#[cfg(test)]
mod tests;

mod track;

mod view;
pub use view::ClientView;
use view::{Radar, Record};

mod replicate;
use replicate::{Cx, Replicate};

pub struct Viewpoint {
  pub center: Vec2,
  pub fov: f32,
  pub target: Option<GridEntity>,
}

#[derive(Default)]
struct Updates {
  buf: BytesMut,
  count: u32,
}
impl Updates {
  fn clear(&mut self) {
    self.buf.clear();
    self.count = 0;
  }

  fn entry(&mut self, slot: u32, mask: u16, fields: &BytesMut) {
    if mask == 0 {
      return;
    }
    self.buf.var_u32(slot);
    self.buf.var_u32(mask as u32);
    self.buf.extend_from_slice(fields);
    self.count += 1;
  }

  fn spawn<E: Replicate>(&mut self, slot: u32, mask: u16, e: &E, cx: &Cx, fields: &BytesMut) {
    self.buf.var_u32(slot);
    self.buf.var_u32((mask | Record::F_SPAWN) as u32);
    self.buf.u8(E::KIND);
    e.header(&mut self.buf, cx);
    self.buf.extend_from_slice(fields);
    self.count += 1;
  }
}

#[derive(Default)]
struct Removals {
  buf: BytesMut,
  count: u32,
}
impl Removals {
  fn clear(&mut self) {
    self.buf.clear();
    self.count = 0;
  }

  fn push(&mut self, slot: u32, died: bool) {
    self.buf.var_u32((slot << 1) | died as u32);
    self.count += 1;
  }
}

#[derive(Default)]
pub struct Encoder {
  out: BytesMut,
  removals: Removals,
  updates: Updates,
  fields: BytesMut,
  own: BytesMut,
  visible: Visible,
  radar: Radar,
}
impl Encoder {
  pub(super) const OPCODE: u8 = 0x02;

  const RESET: u8 = 1 << 0;
  const REMOVALS: u8 = 1 << 1;
  const UPDATES: u8 = 1 << 2;
  const SELF: u8 = 1 << 3;

  pub fn snapshot(&mut self, view: &mut ClientView, world: &World, viewpoint: Viewpoint, tick: u32, dt: f32) -> Bytes {
    self.removals.clear();
    self.updates.clear();
    self.own.clear();

    let mut flags = 0u8;
    if view.reset {
      view.clear();
      flags |= Self::RESET;
    }

    view.stamp = view.stamp.wrapping_add(1);
    let stamp = view.stamp;

    let inner = View::rect(viewpoint.center, viewpoint.fov);
    let outer = View::rect(viewpoint.center, viewpoint.fov / ClientView::HYSTERESIS);
    world.query(outer, &mut self.visible);

    view.mark_seen(&self.visible, world, stamp);
    view.remove_unseen(world, stamp, &mut self.removals);

    let cx = Cx { tick, dt, player_id: view.player_id };
    self.replicate::<Tank>(view, world, inner, stamp, &cx);
    self.replicate::<Shape>(view, world, inner, stamp, &cx);
    self.replicate::<Bullet>(view, world, inner, stamp, &cx);

    let slot = view.slot_of(GridEntity::Tank(view.player_id));
    let focus = view.focus(viewpoint.target);
    let tank = world.tank(view.player_id);
    let own_mask = view.sent.write(&mut self.own, slot, focus, tank, world.rules().regen_delay)
      | self.write_radar(view, world, outer, tick)
      | self.write_leader(view, world, tick);

    let (removals, updates) = (&self.removals, &self.updates);
    let out = &mut self.out;
    out.reserve(8 + removals.buf.len() + updates.buf.len() + self.own.len());
    out.u8(Self::OPCODE);
    out.u16(tick as u16);
    if removals.count > 0 {
      flags |= Self::REMOVALS;
    }
    if updates.count > 0 {
      flags |= Self::UPDATES;
    }
    if own_mask != 0 {
      flags |= Self::SELF;
    }
    out.u8(flags);
    if removals.count > 0 {
      out.var_u32(removals.count);
      out.extend_from_slice(&removals.buf);
    }
    if updates.count > 0 {
      out.var_u32(updates.count);
      out.extend_from_slice(&updates.buf);
    }
    if own_mask != 0 {
      out.u8(own_mask);
      out.extend_from_slice(&self.own);
    }

    view.reset = false;
    out.split().freeze()
  }

  fn replicate<E: Replicate>(&mut self, view: &mut ClientView, world: &World, inner: Rect, stamp: u32, cx: &Cx) {
    let Self { visible, fields, updates, .. } = self;
    for &id in E::ids(visible) {
      let Some(e) = E::get(world, id) else { continue };
      let key = E::key(id);
      fields.clear();
      match view.slot_of(key) {
        Some(slot) => {
          let mask = e.diff(view.record(slot), fields, cx, false);
          updates.entry(slot, mask, fields);
        }
        None if inner.overlaps_circle(e.entity().pos, e.entity().bbox.radius) => {
          let mut rec = Record::new(key, e.entity().serial, cx.tick, stamp);
          e.init(&mut rec);
          let mask = e.diff(&mut rec, fields, cx, true);
          let slot = view.alloc(rec);
          updates.spawn(slot, mask, e, cx, fields);
        }
        None => {}
      }
    }
  }

  fn write_radar(&mut self, view: &mut ClientView, world: &World, near: Rect, tick: u32) -> u8 {
    if !tick.is_multiple_of(Radar::EVERY) {
      return 0;
    }
    self.radar.scan(world, view.player_id, near);
    view.sent.write_radar(&mut self.own, &self.radar)
  }

  fn write_leader(&mut self, view: &mut ClientView, world: &World, tick: u32) -> u8 {
    if !tick.is_multiple_of(Radar::EVERY) {
      return 0;
    }
    let leader = world
      .rules()
      .leader_arrow
      .then(|| world.leader())
      .flatten()
      .filter(|t| t.id != view.player_id && t.level >= world.rules().max_level())
      .map(|t| Quant::vec(t.pos));
    if leader == view.sent.leader {
      return 0;
    }
    match leader {
      Some([x, y]) => {
        self.own.u8(1);
        self.own.var_i32(x);
        self.own.var_i32(y);
      }
      None => self.own.u8(0),
    }
    view.sent.leader = leader;
    view::SelfSent::S_LEADER
  }
}
