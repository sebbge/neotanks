use super::{Tank, cannon::Cannon};
use crate::entity::{
  Bullet,
  bullet::{ShotProfile, Slot},
};

impl Tank {
  pub(crate) fn shoot(&mut self, ids: &crate::Ids) -> Vec<Bullet> {
    let trigger = self.data.i_mouse.left || self.data.i_auto;
    if !self.cannons.iter().any(|c| c.ready(trigger)) {
      return Vec::new();
    }

    let cadence = self.cadence.actual();
    if cadence <= 0.0 {
      return Vec::new();
    }

    if self.cooldown1 <= 0.0 {
      self.cooldown1 = cadence;
      self.shot_mask = 0;
    }

    let secondary = self.cooldown1 <= cadence / 2.0;
    let mask = if secondary { 0b10 } else { 0b01 };

    if (self.shot_mask & mask) != 0 {
      return Vec::new();
    }

    let fires = |c: &Cannon| c.barrel.secondary == secondary && c.ready(trigger);
    let pellets: usize = self.cannons.iter().filter(|c| fires(c)).map(|c| c.barrel.pellets as usize).sum();

    if pellets == 0 {
      return Vec::new();
    }

    let mut bullets = Vec::with_capacity(pellets);
    {
      let mut ids_guard = ids.lock().unwrap();

      for c in &mut self.cannons {
        if fires(c) {
          c.fire_into(&mut self.data, &mut ids_guard, &mut bullets);
        }
      }
    }

    self.shot_mask |= mask;

    for bullet in &mut bullets {
      for m in &mut self.modules {
        m.pre_shoot(&mut self.data, bullet);
      }
    }

    if !secondary && let Some(bullet) = bullets.first() {
      self.data.shot = ShotProfile::of(bullet);
    }

    bullets
  }

  pub(crate) fn reset_alive_bullets(&mut self) {
    self.claimed = 0;
    for c in &mut self.cannons {
      c.alive_bullets = 0;
    }
  }

  pub(crate) fn count_alive_bullet(&mut self, slot: Slot) {
    match slot {
      Slot::Claimed => self.claimed = self.claimed.saturating_add(1),
      Slot::Cannon(i) => {
        if let Some(c) = self.cannons.get_mut(i as usize) {
          c.alive_bullets = c.alive_bullets.saturating_add(1);
        }
      }
    }
  }
}
