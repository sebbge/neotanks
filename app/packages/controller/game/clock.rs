use std::sync::Arc;
use std::sync::atomic::{AtomicU16, AtomicU32, Ordering};
use tokio::time;

pub struct Rate(u32);
impl Rate {
  pub fn normal() -> Self {
    Self(25)
  }

  pub fn hz(&self) -> u32 {
    self.0
  }

  pub fn dt(&self) -> f32 {
    1.0 / self.0 as f32
  }

  pub fn interval(&self) -> time::Interval {
    let mut ticker = time::interval(time::Duration::from_micros(1_000_000 / self.0 as u64));
    ticker.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    ticker
  }
}

#[derive(Clone, Default)]
pub struct ClockHandle {
  tps: Arc<AtomicU16>,
  tick: Arc<AtomicU32>,
}
impl ClockHandle {
  pub fn tps(&self) -> u16 {
    self.tps.load(Ordering::Relaxed)
  }

  pub fn tick(&self) -> u32 {
    self.tick.load(Ordering::Relaxed)
  }
}

pub struct Clock {
  tick: u32,
  count: u32,
  since: time::Instant,
  shared: ClockHandle,
}
impl Clock {
  pub fn new() -> Self {
    Self { tick: 0, count: 0, since: time::Instant::now(), shared: ClockHandle::default() }
  }

  pub fn tick(&self) -> u32 {
    self.tick
  }

  pub fn handle(&self) -> ClockHandle {
    self.shared.clone()
  }

  pub fn advance(&mut self) {
    self.tick = self.tick.wrapping_add(1);
    self.shared.tick.store(self.tick, Ordering::Relaxed);
    self.count += 1;
    let elapsed = self.since.elapsed().as_secs_f32();
    if elapsed >= 1.0 {
      let tps = (self.count as f32 / elapsed).round() as u16;
      self.shared.tps.store(tps, Ordering::Relaxed);
      self.count = 0;
      self.since = time::Instant::now();
    }
  }
}
