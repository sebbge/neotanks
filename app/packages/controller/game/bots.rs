use super::player::IdSource;
use domain::entity::tanks::mods::BotProfile;
use rand::Rng;
use rustc_hash::FxHashMap;
use std::ops::Range;
use std::sync::atomic::Ordering;
use std::vec::Drain;

pub enum BotCommand {
  Summon(u32),
  Target(u32),
}

#[derive(Clone, Copy)]
enum State {
  Alive,
  Respawning(f32),
  Leaving(f32),
}

struct Bot {
  profile: BotProfile,
  managed: bool,
  state: State,
}

pub(super) struct BotRoster {
  ids: IdSource,
  target: u32,
  bots: FxHashMap<u32, Bot>,
  spawns: Vec<(u32, BotProfile)>,
  leaves: Vec<u32>,
}
impl BotRoster {
  const RESPAWN: Range<f32> = 3.0..12.0;
  const REPLACE: Range<f32> = 8.0..25.0;
  const JOIN: Range<f32> = 0.5..6.0;
  const LEAVE: Range<f32> = 2.0..20.0;
  const CHURN: f64 = 0.2;

  pub(super) fn new(ids: IdSource, target: u32) -> Self {
    Self { ids, target, bots: FxHashMap::default(), spawns: Vec::new(), leaves: Vec::new() }
  }

  pub(super) fn spawns(&mut self) -> Drain<'_, (u32, BotProfile)> {
    self.spawns.drain(..)
  }

  pub(super) fn leaves(&mut self) -> Drain<'_, u32> {
    self.leaves.drain(..)
  }

  pub(super) fn command(&mut self, cmd: BotCommand) {
    match cmd {
      BotCommand::Summon(count) => {
        for _ in 0..count {
          self.enlist(false, 0.0);
        }
      }
      BotCommand::Target(target) => self.target = target,
    }
  }

  #[cfg(test)]
  pub(super) fn alive(&self) -> u32 {
    self.bots.values().filter(|b| !matches!(b.state, State::Respawning(_))).count() as u32
  }

  pub(super) fn on_death(&mut self, id: u32) -> bool {
    let Some(bot) = self.bots.get_mut(&id) else { return false };
    let mut rng = rand::rng();
    match bot.state {
      State::Leaving(_) => {
        self.bots.remove(&id);
      }
      _ if rng.random_bool(Self::CHURN) => {
        bot.profile = BotProfile::random(&mut rng);
        bot.state = State::Respawning(rng.random_range(Self::REPLACE));
      }
      _ => bot.state = State::Respawning(rng.random_range(Self::RESPAWN)),
    }
    true
  }

  pub(super) fn tick(&mut self, dt: f32, humans: u32) {
    self.balance(humans);
    let Self { bots, spawns, leaves, .. } = self;
    bots.retain(|&id, bot| match &mut bot.state {
      State::Alive => true,
      State::Respawning(t) => {
        *t -= dt;
        if *t <= 0.0 {
          spawns.push((id, bot.profile.clone()));
          bot.state = State::Alive;
        }
        true
      }
      State::Leaving(t) => {
        *t -= dt;
        if *t > 0.0 {
          return true;
        }
        leaves.push(id);
        false
      }
    });
  }

  fn enlist(&mut self, managed: bool, delay: f32) {
    let id = self.ids.fetch_add(1, Ordering::Relaxed);
    let profile = BotProfile::random(&mut rand::rng());
    self.bots.insert(id, Bot { profile, managed, state: State::Respawning(delay) });
  }

  fn balance(&mut self, humans: u32) {
    let manual = self.bots.values().filter(|b| !b.managed).count() as u32;
    let desired = self.target.saturating_sub(humans + manual);
    let active = |b: &Bot| b.managed && !matches!(b.state, State::Leaving(_));
    let have = self.bots.values().filter(|b| active(b)).count() as u32;
    let mut rng = rand::rng();

    if have < desired {
      for _ in have..desired {
        self.enlist(true, rng.random_range(Self::JOIN));
      }
      return;
    }
    if have == desired {
      return;
    }

    let mut excess: Vec<(bool, u32)> =
      self.bots.iter().filter(|(_, b)| active(b)).map(|(&id, b)| (matches!(b.state, State::Alive), id)).collect();
    excess.sort_unstable();
    for (alive, id) in excess.into_iter().take((have - desired) as usize) {
      if alive {
        if let Some(bot) = self.bots.get_mut(&id) {
          bot.state = State::Leaving(rng.random_range(Self::LEAVE));
        }
      } else {
        self.bots.remove(&id);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::{Arc, atomic::AtomicU32};

  const DT: f32 = 0.04;

  fn run(roster: &mut BotRoster, secs: f32, humans: u32) -> (Vec<(u32, BotProfile)>, Vec<u32>) {
    let (mut spawn, mut leave) = (Vec::new(), Vec::new());
    for _ in 0..(secs / DT) as u32 {
      roster.tick(DT, humans);
      spawn.extend(roster.spawns());
      leave.extend(roster.leaves());
    }
    (spawn, leave)
  }

  fn roster() -> BotRoster {
    BotRoster::new(Arc::new(AtomicU32::new(1000)), 0)
  }

  #[test]
  fn fills_population_target() {
    let mut r = roster();
    r.command(BotCommand::Target(5));
    let (spawn, leave) = run(&mut r, BotRoster::JOIN.end + 1.0, 0);
    assert_eq!(spawn.len(), 5);
    assert!(leave.is_empty());
    assert_eq!(r.alive(), 5);
  }

  #[test]
  fn humans_push_managed_bots_out() {
    let mut r = roster();
    r.command(BotCommand::Target(5));
    run(&mut r, BotRoster::JOIN.end + 1.0, 0);
    let (spawn, leave) = run(&mut r, BotRoster::LEAVE.end + 1.0, 2);
    assert!(spawn.is_empty());
    assert_eq!(leave.len(), 2);
    assert_eq!(r.alive(), 3);
  }

  #[test]
  fn summoned_bots_count_toward_target_and_stay() {
    let mut r = roster();
    r.command(BotCommand::Summon(2));
    r.command(BotCommand::Target(5));
    let (spawn, _) = run(&mut r, BotRoster::JOIN.end + 1.0, 0);
    assert_eq!(spawn.len(), 5);
    r.command(BotCommand::Target(0));
    let (_, leave) = run(&mut r, BotRoster::LEAVE.end + 1.0, 0);
    assert_eq!(leave.len(), 3);
    assert_eq!(r.alive(), 2);
  }

  #[test]
  fn dead_bots_respawn_with_same_id() {
    let mut r = roster();
    r.command(BotCommand::Summon(1));
    let (spawn, _) = run(&mut r, DT * 2.0, 0);
    let id = spawn[0].0;
    assert!(r.on_death(id));
    assert!(!r.on_death(id + 1));
    assert_eq!(r.alive(), 0);
    let (spawn, _) = run(&mut r, BotRoster::REPLACE.end + 1.0, 0);
    assert_eq!(spawn.len(), 1);
    assert_eq!(spawn[0].0, id);
  }
}
