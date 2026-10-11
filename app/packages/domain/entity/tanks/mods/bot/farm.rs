use super::super::ballistics::Ballistics;
use super::profile::BotProfile;
use super::{BotAI, Mode, Track};
use engine::meta::tank_module::*;
use rand::Rng;

impl BotAI {
  const CROWDED_SHAPE: f32 = 700.0;
  const CLAIM_REACH: f32 = 1000.0;
  const CLAIMED: f32 = 0.05;
  const CONTESTED: f32 = 0.6;
  const PRIZE_XP: f32 = 130.0;
  const STICKY: f32 = 1.35;
  const SUNK_COST: f32 = 2.0;
  const INTRUDER_TOLERANCE: f32 = 0.85;
  const COMMIT_TIME: f32 = 4.0;
  const ENGAGE_REACH: f32 = 900.0;
  const CROWD_SHY: f32 = 0.35;
  const CROWD_BOLD: f32 = 0.8;

  pub(super) fn pick_shape(&self, tank: &TankData, b: &Ballistics, dt: f32) -> Option<Track> {
    let pos = tank.pos;
    let dps = (tank.shot.damage / tank.cadence.actual().max(0.05)).max(1.0);
    let speed = Ballistics::top_speed(tank.acceleration.actual()) / dt.max(1e-3);
    let reach = b.range() * 0.55;
    let patience = self.profile.attention * 60.0 + 10.0;
    let current = if self.mode == Mode::Farm { self.target.map(|t| t.id) } else { None };

    let mut best: Option<(f32, &SeenShape)> = None;
    for s in self.senses.shapes.iter().filter(|s| !self.exposed(s.pos)) {
      let ttk = s.health / dps;
      if ttk > patience * (1.0 + self.greed(s.xp)) && Some(s.id) != current {
        continue;
      }
      let mine = s.pos.distance(pos);
      let travel = (mine - reach).max(0.0) / speed;
      let mut value = s.xp as f32 / (ttk + travel + 0.8);
      let others = || self.senses.tanks.iter().chain(&self.senses.allies).map(|t| t.pos.distance(s.pos));
      let crowd = others().filter(|&d| d < Self::CROWDED_SHAPE).count() as i32;
      let hp = s.health / s.max_health.max(1.0);
      let greed = self.greed(s.xp);
      let commitment = if Some(s.id) == current { (self.engaged / Self::COMMIT_TIME).min(1.0) } else { 0.0 };
      let claim = if others().any(|d| d < mine && d < Self::CLAIM_REACH) {
        BotProfile::lerp(Self::CLAIMED, Self::CONTESTED, greed) * BotProfile::lerp(1.0, hp, 1.0 - greed)
      } else {
        1.0
      };
      let shy = BotProfile::lerp(Self::CROWD_SHY, Self::CROWD_BOLD, greed);
      let crowding = BotProfile::lerp(shy, Self::INTRUDER_TOLERANCE, commitment);
      value *= crowding.powi(crowd) * BotProfile::lerp(claim, 1.0, commitment);
      if Some(s.id) == current {
        value *= Self::STICKY * (1.0 + Self::SUNK_COST * (1.0 - hp) * commitment);
      }
      if best.is_none_or(|(v, _)| value > v) {
        best = Some((value, s));
      }
    }
    best.map(|(_, s)| Track::from(s))
  }

  pub(super) fn farm_desire(&self, tank: &TankData, b: &Ballistics, hp: f32, rng: &mut impl Rng) -> Vec2 {
    let Some(t) = self.target else { return self.steer.keys * 0.3 };
    let (dir, d) = tank.dir_dist_to(t.pos);
    let margin = 110.0 + 110.0 * (1.0 - hp) + self.profile.caution * 120.0;
    let comfort = t.radius + tank.bbox.radius + margin + (b.range() * 0.08).min(120.0);
    if d < comfort {
      dir * -((comfort - d) / comfort * 2.5).min(1.0)
    } else if d > comfort + 260.0 {
      dir * ((d - comfort) / 300.0).min(1.0)
    } else if rng.random_bool((self.profile.fidget * 0.25) as f64) {
      dir.perp() * self.strafe * 0.4
    } else {
      Vec2::ZERO
    }
  }

  pub(super) fn track_engagement(&mut self, tank: &TankData, dt: f32) {
    if let (Mode::Farm, Some(t)) = (self.mode, self.target)
      && t.pos.distance_squared(tank.pos) < Self::ENGAGE_REACH * Self::ENGAGE_REACH
    {
      self.engaged += dt;
    }
  }

  fn greed(&self, xp: u32) -> f32 {
    (xp as f32 / Self::PRIZE_XP).min(1.0) * self.profile.aggression
  }
}
