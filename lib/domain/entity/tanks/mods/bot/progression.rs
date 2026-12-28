use super::profile::{BotProfile, Build};
use engine::meta::tank_module::*;
use rand::Rng;

#[derive(Default)]
pub struct Progression {
  upgrade_in: Option<f32>,
  evolve_in: Option<f32>,
}
impl Progression {
  pub fn update(&mut self, tank: &mut TankData, σ: &Step, profile: &BotProfile, rng: &mut impl Rng) {
    self.spend(tank, σ.dt, profile, rng);
    self.evolve(tank, σ, profile, rng);
  }

  fn spend(&mut self, tank: &mut TankData, dt: f32, profile: &BotProfile, rng: &mut impl Rng) {
    if tank.stat_points == 0 {
      self.upgrade_in = None;
      return;
    }
    let t = self.upgrade_in.get_or_insert_with(|| rng.random_range(0.5..4.0));
    *t -= dt;
    if *t > 0.0 {
      return;
    }
    self.upgrade_in = Some(rng.random_range(0.12..0.45));
    tank.requests.upgrade = Self::next_stat(tank, profile.build);
  }

  fn evolve(&mut self, tank: &mut TankData, σ: &Step, profile: &BotProfile, rng: &mut impl Rng) {
    let ready = σ.tree.options(tank.mid).filter(|(level, to)| !to.is_empty() && tank.level as u32 >= *level);
    let Some((_, options)) = ready else {
      self.evolve_in = None;
      return;
    };
    let t = self.evolve_in.get_or_insert_with(|| rng.random_range(1.5..7.0));
    *t -= σ.dt;
    if *t > 0.0 {
      return;
    }
    self.evolve_in = Some(5.0);

    let weight = |mid: u16| σ.tree.traits(mid).map_or(0.0, |t| profile.build.class_weight(t.tags));
    let total: f32 = options.iter().map(|&mid| weight(mid)).sum();
    if total <= 0.0 {
      return;
    }
    let mut roll = rng.random_range(0.0..total);
    tank.requests.evolve = options.iter().copied().filter(|&mid| weight(mid) > 0.0).find(|&mid| {
      roll -= weight(mid);
      roll <= 0.0
    });
  }

  fn next_stat(tank: &TankData, build: Build) -> Option<u8> {
    let room = |id: u8, cap: u8| tank.stats.iter().any(|s| s.id == id && s.value < s.max.min(cap));
    build
      .priorities()
      .iter()
      .find(|&&(id, cap)| room(id, cap))
      .map(|&(id, _)| id)
      .or_else(|| Build::fallback().iter().copied().find(|&id| room(id, u8::MAX)))
  }
}
