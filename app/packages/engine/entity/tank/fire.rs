use super::{Tank, cannon::Cannon};
use crate::entity::{
  Bullet,
  bullet::{ShotProfile, Slot},
};

impl Tank {
  pub(crate) fn shoot(&mut self, ids: &crate::Ids) -> Vec<Bullet> {
    let mut bullets = Vec::new();
    let primary = self.fire_body(ids, &mut bullets);
    let volleys = self.fire_turrets(ids, &mut bullets);

    for bullet in &mut bullets {
      for m in &mut self.modules {
        m.pre_shoot(&mut self.data, bullet);
      }
    }

    if primary && let Some(bullet) = bullets.first() {
      self.data.shot = ShotProfile::of(bullet);
    }
    for (t, first) in volleys {
      self.data.turrets[t].shot = ShotProfile::of(&bullets[first]);
    }

    bullets
  }

  fn fire_body(&mut self, ids: &crate::Ids, out: &mut Vec<Bullet>) -> bool {
    let trigger = self.data.i_mouse.left || self.data.i_auto;
    let armed = |c: &Cannon| c.turret.is_none() && c.ready(trigger);
    if !self.cannons.iter().any(armed) {
      return false;
    }

    let cadence = self.cadence.actual();
    if cadence <= 0.0 {
      return false;
    }

    if self.cooldown1 <= 0.0 {
      self.cooldown1 = cadence;
      self.shot_mask = 0;
      for c in &mut self.cannons {
        c.wait = c.wait.saturating_sub(1);
      }
    }

    let secondary = self.cooldown1 <= cadence / 2.0;
    let mask = if secondary { 0b10 } else { 0b01 };

    if (self.shot_mask & mask) != 0 {
      return false;
    }

    let fires = |c: &Cannon| armed(c) && c.barrel.secondary == secondary && c.wait == 0;
    let pellets: usize = self.cannons.iter().filter(|c| fires(c)).map(|c| c.barrel.pellets as usize).sum();

    if pellets == 0 {
      return false;
    }

    out.reserve(pellets);
    {
      let mut ids_guard = ids.lock().unwrap();
      let (at, facing) = (self.data.pos, self.data.i_angle);
      for c in &mut self.cannons {
        if fires(c) {
          c.fire_into(&self.data, at, facing, &mut ids_guard, out);
        }
      }
    }

    self.shot_mask |= mask;
    !secondary
  }

  fn fire_turrets(&mut self, ids: &crate::Ids, out: &mut Vec<Bullet>) -> Vec<(usize, usize)> {
    let mut volleys = Vec::new();
    let haste = self.data.cadence.actual() / self.data.cadence.base().max(1e-3);

    for t in 0..self.data.turrets.len() {
      let turret = &self.data.turrets[t];
      if !turret.trigger || turret.cooldown > 0.0 {
        continue;
      }
      let (at, facing) = (turret.pos(&self.data), turret.angle);
      let first = out.len();
      {
        let mut ids_guard = ids.lock().unwrap();
        for c in &mut self.cannons {
          if c.turret == Some(t as u8) && c.ready(true) {
            c.fire_into(&self.data, at, facing, &mut ids_guard, out);
          }
        }
      }
      if out.len() > first {
        let turret = &mut self.data.turrets[t];
        turret.cooldown = turret.cadence * haste;
        volleys.push((t, first));
      }
    }
    volleys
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
