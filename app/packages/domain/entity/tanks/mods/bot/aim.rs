use super::profile::BotProfile;
use engine::meta::tank_module::*;
use rand::Rng;
use std::f32::consts::TAU;

pub struct Aim {
  pub angle: f32,
  turn: f32,
  phases: [f32; 3],
}
impl Aim {
  const MAX_TURN: f32 = 28.0;
  const WOBBLE_FREQS: [f32; 3] = [1.3, 2.9, 6.1];
  const WOBBLE_GAINS: [f32; 3] = [1.0, 0.6, 0.3];

  pub fn new(rng: &mut impl Rng) -> Self {
    Self {
      angle: rng.random_range(-std::f32::consts::PI..std::f32::consts::PI),
      turn: 0.0,
      phases: [rng.random_range(0.0..TAU), rng.random_range(0.0..TAU), rng.random_range(0.0..TAU)],
    }
  }

  pub fn track(&mut self, desired: f32, rate: f32, dt: f32, profile: &BotProfile) {
    let omega = profile.by_skill(7.0, 16.0);
    let zeta = profile.by_skill(0.55, 0.85);
    let err = Angle::wrap(desired - self.angle);
    let accel = omega * omega * err + 2.0 * zeta * omega * (rate - self.turn);
    self.turn = (self.turn + accel * dt).clamp(-Self::MAX_TURN, Self::MAX_TURN);
    self.angle = Angle::wrap(self.angle + self.turn * dt);
  }

  pub fn wobble(&self, clock: f32) -> f32 {
    let total: f32 = Self::WOBBLE_GAINS.iter().sum();
    Self::WOBBLE_FREQS
      .iter()
      .zip(Self::WOBBLE_GAINS)
      .zip(self.phases)
      .map(|((f, g), p)| (clock * f + p).sin() * g)
      .sum::<f32>()
      / total
  }

  pub fn noise(profile: &BotProfile, dist: f32, stress: f32) -> f32 {
    let pixels = profile.by_skill(42.0, 12.0) / dist.max(120.0);
    let base = profile.by_skill(0.045, 0.01);
    (pixels + base) * (1.0 + stress)
  }

  pub fn on_target(&self, desired: f32, dist: f32, radius: f32, profile: &BotProfile) -> bool {
    let tolerance = (radius + 12.0).atan2(dist.max(1.0)) * profile.by_skill(2.2, 1.3);
    Angle::wrap(desired - self.angle).abs() < tolerance
  }
}
