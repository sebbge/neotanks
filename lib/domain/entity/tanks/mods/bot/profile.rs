use crate::entity::tanks::{mods::stat, role};
use engine::meta::tank_module::Tags;
use rand::Rng;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Build {
  Spammer,
  Sniper,
  Tank,
  Balanced,
}
impl Build {
  pub fn priorities(self) -> &'static [(u8, u8)] {
    match self {
      Self::Spammer => &[
        (stat::RELOAD, 3),
        (stat::DAMAGE, 3),
        (stat::PENETRATION, 3),
        (stat::SPEED, 2),
        (stat::RELOAD, 7),
        (stat::DAMAGE, 7),
        (stat::PENETRATION, 7),
        (stat::BULLET_SPEED, 5),
        (stat::SPEED, 5),
        (stat::HEALTH, 3),
        (stat::REGEN, 3),
      ],
      Self::Sniper => &[
        (stat::BULLET_SPEED, 3),
        (stat::DAMAGE, 3),
        (stat::PENETRATION, 3),
        (stat::RELOAD, 3),
        (stat::BULLET_SPEED, 7),
        (stat::DAMAGE, 7),
        (stat::PENETRATION, 7),
        (stat::RELOAD, 7),
        (stat::SPEED, 5),
        (stat::HEALTH, 3),
      ],
      Self::Tank => &[
        (stat::HEALTH, 3),
        (stat::REGEN, 3),
        (stat::SPEED, 3),
        (stat::HEALTH, 7),
        (stat::REGEN, 7),
        (stat::BODY, 4),
        (stat::DAMAGE, 5),
        (stat::RELOAD, 5),
        (stat::SPEED, 7),
        (stat::BODY, 7),
      ],
      Self::Balanced => &[
        (stat::SPEED, 2),
        (stat::RELOAD, 2),
        (stat::DAMAGE, 2),
        (stat::PENETRATION, 2),
        (stat::HEALTH, 2),
        (stat::REGEN, 2),
        (stat::BULLET_SPEED, 3),
        (stat::RELOAD, 5),
        (stat::DAMAGE, 5),
        (stat::PENETRATION, 5),
        (stat::SPEED, 5),
        (stat::HEALTH, 4),
        (stat::REGEN, 4),
        (stat::BULLET_SPEED, 6),
      ],
    }
  }

  pub fn fallback() -> &'static [u8] {
    &[
      stat::RELOAD,
      stat::DAMAGE,
      stat::PENETRATION,
      stat::SPEED,
      stat::BULLET_SPEED,
      stat::HEALTH,
      stat::REGEN,
      stat::BODY,
    ]
  }

  pub fn class_weight(self, tags: Tags) -> f32 {
    if tags.has(role::DRONES) || tags.has(role::BOSS) || tags.has(role::SUPPORT) {
      return 0.0;
    }
    match self {
      Self::Sniper if tags.has(role::SNIPER) => 6.0,
      Self::Sniper if tags.has(role::CLOSE) => 0.3,
      Self::Spammer if tags.has(role::SPRAY) => 3.0,
      Self::Spammer if tags.has(role::HEAVY) => 2.0,
      Self::Tank if tags.has(role::MELEE) => 3.0,
      Self::Tank if tags.has(role::FLANK) => 2.0,
      _ => 1.0,
    }
  }

  fn random(rng: &mut impl Rng) -> Self {
    match rng.random_range(0..10) {
      0..=4 => Self::Spammer,
      5..=6 => Self::Balanced,
      7..=8 => Self::Sniper,
      _ => Self::Tank,
    }
  }
}

#[derive(Clone, Debug)]
pub struct BotProfile {
  pub name: String,
  pub skill: f32,
  pub reaction: f32,
  pub aggression: f32,
  pub caution: f32,
  pub autofire: bool,
  pub build: Build,
  pub attention: f32,
  pub fidget: f32,
}
impl BotProfile {
  pub fn random(rng: &mut impl Rng) -> Self {
    let skill = (rng.random_range(0.0..1.0) + rng.random_range(0.0..1.0)) * 0.5;
    let aggression = rng.random_range(0.15..0.95);
    Self {
      name: Self::random_name(rng),
      skill,
      reaction: Self::lerp(0.32, 0.13, skill) * rng.random_range(0.85..1.15),
      aggression,
      caution: (Self::lerp(0.45, 0.22, aggression) + rng.random_range(-0.05..0.05)).clamp(0.15, 0.55),
      autofire: rng.random_bool(0.6),
      build: Build::random(rng),
      attention: rng.random_range(0.55..1.0),
      fidget: rng.random_range(0.0..1.0),
    }
  }

  pub fn by_skill(&self, low: f32, high: f32) -> f32 {
    Self::lerp(low, high, self.skill)
  }

  pub(super) fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
  }
}
