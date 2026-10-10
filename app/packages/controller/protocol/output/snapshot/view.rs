use super::Removals;
use super::track::Track;
use crate::protocol::{quant::Quant, wire::WireWrite};
use bytes::BytesMut;
use engine::entity::Tank;
use engine::world::{GridEntity, Visible, WorldManager};
use rustc_hash::FxHashMap;
use std::{cmp::Reverse, collections::BinaryHeap};

pub(super) struct Record {
  pub(super) key: GridEntity,
  pub(super) serial: u32,
  pub(super) seen: u32,
  pub(super) track: Track,
  pub(super) health: u8,
  pub(super) level: u8,
  pub(super) radius: u32,
  pub(super) mid: u16,
  pub(super) shots: Vec<u8>,
}
impl Record {
  pub(super) const F_POS: u8 = 1 << 0;
  pub(super) const F_VEL: u8 = 1 << 1;
  pub(super) const F_ANGLE: u8 = 1 << 2;
  pub(super) const F_HEALTH: u8 = 1 << 3;
  pub(super) const F_FIRE: u8 = 1 << 4;
  pub(super) const F_LEVEL: u8 = 1 << 5;
  pub(super) const F_MODEL: u8 = 1 << 6;
  pub(super) const F_SPAWN: u8 = 1 << 7;

  pub(super) fn new(key: GridEntity, serial: u32, tick: u32, seen: u32) -> Self {
    Self { key, serial, seen, track: Track::at(tick), health: 255, level: 0, radius: 0, mid: 0, shots: Vec::new() }
  }
}

#[derive(Default)]
pub(super) struct SelfSent {
  slot: Option<u32>,
  progress: Option<(u8, u32, u8)>,
  stats: Option<Vec<(u8, u8, u8)>>,
  fov: Option<u32>,
}
impl SelfSent {
  pub(super) const S_SLOT: u8 = 1 << 0;
  pub(super) const S_PROGRESS: u8 = 1 << 1;
  pub(super) const S_STATS: u8 = 1 << 2;
  pub(super) const S_VIEW: u8 = 1 << 3;

  pub(super) fn write(&mut self, buf: &mut BytesMut, slot: Option<u32>, tank: Option<&Tank>) -> u8 {
    let mut mask = 0u8;

    if slot != self.slot {
      self.slot = slot;
      buf.var_u32(slot.map_or(0, |s| s + 1));
      mask |= Self::S_SLOT;
    }

    let Some(t) = tank else {
      return mask;
    };

    let progress = (t.level, t.xp, t.stat_points);
    if self.progress != Some(progress) {
      self.progress = Some(progress);
      buf.u8(t.level);
      buf.var_u32(t.xp);
      buf.u8(t.stat_points);
      mask |= Self::S_PROGRESS;
    }

    let stats = t.stats();
    if self.stats.as_ref() != Some(&stats) {
      buf.u8(stats.len().min(255) as u8);
      for &(id, value, max) in stats.iter().take(255) {
        buf.u8(id);
        buf.u8(value);
        buf.u8(max);
      }
      self.stats = Some(stats);
      mask |= Self::S_STATS;
    }

    let fov = Quant::fov(t.fov.actual());
    if self.fov != Some(fov) {
      self.fov = Some(fov);
      buf.var_u32(fov);
      mask |= Self::S_VIEW;
    }

    mask
  }
}

pub struct ClientView {
  pub player_id: u32,
  slots: Vec<Option<Record>>,
  free: BinaryHeap<Reverse<u32>>,
  index: FxHashMap<GridEntity, u32>,
  pub(super) stamp: u32,
  pub(super) reset: bool,
  pub(super) sent: SelfSent,
}
impl ClientView {
  pub(super) const HYSTERESIS: f32 = 1.1;

  pub fn new(player_id: u32) -> Self {
    Self {
      player_id,
      slots: Vec::new(),
      free: BinaryHeap::new(),
      index: FxHashMap::default(),
      stamp: 0,
      reset: false,
      sent: SelfSent::default(),
    }
  }

  pub fn request_reset(&mut self) {
    self.reset = true;
  }

  pub fn needs_reset(&self) -> bool {
    self.reset
  }

  pub fn slot_of(&self, key: GridEntity) -> Option<u32> {
    self.index.get(&key).copied()
  }

  pub(super) fn clear(&mut self) {
    self.slots.clear();
    self.free.clear();
    self.index.clear();
    self.sent = SelfSent::default();
  }

  pub(super) fn alloc(&mut self, rec: Record) -> u32 {
    let key = rec.key;
    let slot = match self.free.pop() {
      Some(Reverse(slot)) => {
        self.slots[slot as usize] = Some(rec);
        slot
      }
      None => {
        self.slots.push(Some(rec));
        (self.slots.len() - 1) as u32
      }
    };
    self.index.insert(key, slot);
    slot
  }

  #[cfg(test)]
  pub(super) fn records(&self) -> impl Iterator<Item = (u32, &Record)> {
    self.slots.iter().enumerate().filter_map(|(i, r)| r.as_ref().map(|r| (i as u32, r)))
  }

  pub(super) fn record(&mut self, slot: u32) -> &mut Record {
    self.slots[slot as usize].as_mut().expect("indexed slot must hold a record")
  }

  pub(super) fn mark_seen(&mut self, visible: &Visible, world: &WorldManager, stamp: u32) {
    for key in visible.keys() {
      if let Some(slot) = self.slot_of(key)
        && let Some(e) = world.entity(key)
      {
        let rec = self.record(slot);
        if rec.serial == e.serial {
          rec.seen = stamp;
        }
      }
    }
  }

  pub(super) fn remove_unseen(&mut self, world: &WorldManager, stamp: u32, removals: &mut Removals) {
    for slot in 0..self.slots.len() {
      let Some(rec) = &self.slots[slot] else { continue };
      if rec.seen == stamp {
        continue;
      }
      let (key, serial) = (rec.key, rec.serial);
      let died = world.entity(key).is_none_or(|e| e.serial != serial);
      removals.push(slot as u32, died);
      self.index.remove(&key);
      self.slots[slot] = None;
      self.free.push(Reverse(slot as u32));
    }
  }
}
