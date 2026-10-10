use super::{Tank, TankData};
use crate::world::rules::WorldRules;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StatLevel {
  pub id: u8,
  pub value: u8,
  pub max: u8,
}

impl Tank {
  pub fn gain_xp(&mut self, amount: u32, rules: &WorldRules) {
    self.xp += amount;
    if !self.traits.levels {
      return;
    }
    let level = rules.level_for(self.xp);
    if level > self.level {
      self.level = level;
      self.data.recount_points(rules);
      for m in &mut self.modules {
        m.on_level_up(&mut self.data, level);
      }
    }
  }

  pub(crate) fn set_level(&mut self, level: u8, rules: &WorldRules) {
    let level = level.clamp(1, rules.max_level());
    self.set_progress(rules.levels[level as usize - 1], level, rules);
  }

  pub(crate) fn set_xp(&mut self, xp: u32, rules: &WorldRules) {
    let level = if self.traits.levels { rules.level_for(xp) } else { self.level };
    self.set_progress(xp, level, rules);
  }

  fn set_progress(&mut self, xp: u32, level: u8, rules: &WorldRules) {
    self.xp = xp;
    self.level = level;
    self.data.recount_points(rules);
  }

  pub(crate) fn upgrade_stat(&mut self, id: u8) -> bool {
    if self.stat_points == 0 {
      return false;
    }
    let Some(stat) = self.data.stats.iter_mut().find(|s| s.id == id && s.value < s.max) else {
      return false;
    };
    stat.value += 1;
    self.stat_points -= 1;
    true
  }

  pub(crate) fn inherit_stats(&mut self, prev: &[StatLevel], rules: &WorldRules) {
    for stat in &mut self.data.stats {
      if let Some(old) = prev.iter().find(|s| s.id == stat.id) {
        stat.value = old.value.min(stat.max);
      }
    }
    self.data.recount_points(rules);
  }
}

impl TankData {
  #[inline]
  pub fn stat(&self, id: u8) -> u8 {
    self.stats.iter().find(|s| s.id == id).map_or(0, |s| s.value)
  }

  pub(crate) fn recount_points(&mut self, rules: &WorldRules) {
    if self.stats.is_empty() {
      self.stat_points = 0;
      return;
    }
    let spent: u32 = self.stats.iter().map(|s| s.value as u32).sum();
    self.stat_points = (rules.stat_points(self.level) as u32).saturating_sub(spent) as u8;
  }
}
