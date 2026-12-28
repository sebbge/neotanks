use super::Removals;
use super::track::Track;
use crate::protocol::{quant::Quant, wire::WireWrite};
use bytes::BytesMut;
use engine::entity::{Tank, tank::StatLevel};
use engine::types::{Paint, Rect};
use engine::world::{GridEntity, Visible, World};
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
  pub(super) paint: Paint,
  pub(super) shots: Vec<u8>,
  pub(super) turrets: Vec<u16>,
}
impl Record {
  pub(super) const F_POS: u16 = 1 << 0;
  pub(super) const F_VEL: u16 = 1 << 1;
  pub(super) const F_ANGLE: u16 = 1 << 2;
  pub(super) const F_HEALTH: u16 = 1 << 3;
  pub(super) const F_FIRE: u16 = 1 << 4;
  pub(super) const F_SPAWN: u16 = 1 << 5;
  pub(super) const F_TURRET: u16 = 1 << 6;
  pub(super) const F_LEVEL: u16 = 1 << 7;
  pub(super) const F_MODEL: u16 = 1 << 8;

  pub(super) fn new(key: GridEntity, serial: u32, tick: u32, seen: u32) -> Self {
    Self {
      key,
      serial,
      seen,
      track: Track::at(tick),
      health: 255,
      level: 0,
      radius: 0,
      mid: 0,
      paint: Paint::Auto,
      shots: Vec::new(),
      turrets: Vec::new(),
    }
  }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Focus {
  Slot(u32),
  Base(u8),
}
impl Focus {
  fn encode(self) -> u32 {
    match self {
      Self::Slot(slot) => (slot + 1) << 1,
      Self::Base(idx) => ((idx as u32) << 1) | 1,
    }
  }

  #[cfg(test)]
  pub(super) fn decode(v: u32) -> Option<Self> {
    match v {
      0 => None,
      v if v & 1 == 1 => Some(Self::Base((v >> 1) as u8)),
      v => Some(Self::Slot((v >> 1) - 1)),
    }
  }
}

#[derive(Default, PartialEq)]
pub(super) struct Radar(Vec<[u8; 2]>);
impl Radar {
  pub(super) const EVERY: u32 = 4;
  const MAX: usize = 64;

  pub(super) fn scan(&mut self, world: &World, owner: u32, near: Rect) {
    let (min, max) = world.bounds().split();
    let cell = |v: f32, lo: f32, hi: f32| ((v - lo) / (hi - lo) * 255.0).round().clamp(0.0, 255.0) as u8;
    self.0.clear();
    self.0.extend(
      world
        .bullets()
        .filter(|b| b.owner_id == owner && !b.is_dead() && !near.overlaps_circle(b.pos, b.bbox.radius))
        .map(|b| {
          let (x, y) = b.pos.split();
          [cell(x, min.split().0, max.split().0), cell(y, min.split().1, max.split().1)]
        })
        .take(Self::MAX),
    );
  }
}

#[derive(Default)]
pub(super) struct SelfSent {
  slot: Option<u32>,
  focus: Option<Focus>,
  progress: Option<(u8, u32, u8, u32)>,
  stats: Option<Vec<StatLevel>>,
  fov: Option<u32>,
  vitals: Option<[u32; 4]>,
  radar: Radar,
  pub(super) leader: Option<[i32; 2]>,
}
impl SelfSent {
  pub(super) const S_SLOT: u8 = 1 << 0;
  pub(super) const S_PROGRESS: u8 = 1 << 1;
  pub(super) const S_STATS: u8 = 1 << 2;
  pub(super) const S_VIEW: u8 = 1 << 3;
  pub(super) const S_FOCUS: u8 = 1 << 4;
  pub(super) const S_VITALS: u8 = 1 << 5;
  pub(super) const S_RADAR: u8 = 1 << 6;
  pub(super) const S_LEADER: u8 = 1 << 7;

  pub(super) fn write(
    &mut self,
    buf: &mut BytesMut,
    slot: Option<u32>,
    focus: Option<Focus>,
    tank: Option<&Tank>,
    regen_delay: f32,
  ) -> u8 {
    let mut mask = 0u8;

    if slot != self.slot {
      self.slot = slot;
      buf.var_u32(slot.map_or(0, |s| s + 1));
      mask |= Self::S_SLOT;
    }

    if focus != self.focus {
      self.focus = focus;
      buf.var_u32(focus.map_or(0, Focus::encode));
      mask |= Self::S_FOCUS;
    }

    let Some(t) = tank else {
      return mask;
    };

    let progress = (t.level, t.xp, t.stat_points, t.kills);
    if self.progress != Some(progress) {
      self.progress = Some(progress);
      buf.u8(t.level);
      buf.var_u32(t.xp);
      buf.u8(t.stat_points);
      buf.var_u32(t.kills);
      mask |= Self::S_PROGRESS;
    }

    if self.stats.as_deref() != Some(&t.stats[..]) {
      buf.u8(t.stats.len().min(255) as u8);
      for stat in t.stats.iter().take(255) {
        buf.u8(stat.id);
        buf.u8(stat.value);
        buf.u8(stat.max);
      }
      self.stats = Some(t.stats.clone());
      mask |= Self::S_STATS;
    }

    let fov = Quant::fov(t.fov.actual());
    if self.fov != Some(fov) {
      self.fov = Some(fov);
      buf.var_u32(fov);
      mask |= Self::S_VIEW;
    }

    let vitals = Self::vitals(t, regen_delay);
    if self.vitals != Some(vitals) {
      self.vitals = Some(vitals);
      for v in vitals {
        buf.var_u32(v);
      }
      mask |= Self::S_VITALS;
    }

    mask
  }

  pub(super) fn write_radar(&mut self, buf: &mut BytesMut, radar: &Radar) -> u8 {
    if *radar == self.radar {
      return 0;
    }
    buf.var_u32(radar.0.len() as u32);
    for &[x, y] in &radar.0 {
      buf.u8(x);
      buf.u8(y);
    }
    self.radar.0.clone_from(&radar.0);
    Self::S_RADAR
  }

  pub(super) fn vitals(t: &Tank, regen_delay: f32) -> [u32; 4] {
    let tenths = |secs: f32| (secs.max(0.0) * 10.0).ceil() as u32;
    let max = t.max_health.actual();
    let regen = if t.health < max { tenths(regen_delay - t.t_since_damage) } else { 0 };
    [t.health.round() as u32, max.round() as u32, regen, tenths(t.t_invulnerable)]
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

  pub(super) fn focus(&self, target: Option<GridEntity>) -> Option<Focus> {
    match target? {
      GridEntity::Base(idx) => Some(Focus::Base(idx)),
      key => self.slot_of(key).map(Focus::Slot),
    }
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

  pub(super) fn mark_seen(&mut self, visible: &Visible, world: &World, stamp: u32) {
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

  pub(super) fn remove_unseen(&mut self, world: &World, stamp: u32, removals: &mut Removals) {
    for slot in 0..self.slots.len() {
      let Some(rec) = &self.slots[slot] else { continue };
      if rec.seen == stamp {
        continue;
      }
      let (key, serial) = (rec.key, rec.serial);
      let died = world.entity(key).is_none_or(|e| e.serial != serial) && !world.vanished(key);
      removals.push(slot as u32, died);
      self.index.remove(&key);
      self.slots[slot] = None;
      self.free.push(Reverse(slot as u32));
    }
  }
}
