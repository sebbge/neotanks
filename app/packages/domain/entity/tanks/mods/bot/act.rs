use super::super::ballistics::Ballistics;
use super::aim::Aim;
use super::steer::{Context, Steer};
use super::{BotAI, Mode};
use engine::meta::tank_module::*;
use rand::Rng;

impl BotAI {
  pub(super) fn plan(&mut self, tank: &TankData, σ: &Step, b: &Ballistics, hp: f32, rng: &mut impl Rng) {
    if self.juke_in <= 0.0 {
      self.strafe = -self.strafe;
      self.juke_in = self.profile.by_skill(2.4, 0.7) * rng.random_range(0.6..1.4);
    }

    let desire = match self.mode {
      Mode::Fight => self.fight_desire(tank, b, hp),
      Mode::Siege => self.siege_desire(tank, b),
      Mode::Defend => self.guard_desire(tank),
      Mode::Mend => self.target.map_or(Vec2::ZERO, |p| tank.dir_dist_to(p.pos).0),
      Mode::Flee => self.flee_desire(tank, σ.bounds, b.range()),
      Mode::Farm => self.farm_desire(tank, b, hp, rng),
      Mode::Explore => self.explore_desire(tank, σ.bounds, rng),
      Mode::Idle => {
        self.steer.keys = Vec2::ZERO;
        self.fire_intent = self.profile.autofire;
        return;
      }
    };

    let ctx = Context {
      pos: tank.pos,
      vel: tank.vel,
      accel: tank.acceleration.actual(),
      radius: tank.bbox.radius,
      health: tank.health,
      bounds: *σ.bounds,
      bullets: &self.senses.bullets,
      shapes: &self.senses.shapes,
      tanks: &self.senses.tanks,
      hostile: &self.senses.hostile,
      dodge: self.profile.by_skill(0.7, 1.8),
      ram: None,
    };
    self.steer.choose(desire, &ctx);

    self.fire_intent = match self.mode {
      Mode::Fight | Mode::Farm => self.target.is_some() || self.profile.autofire,
      Mode::Siege => self.target.is_some_and(|t| t.pos.distance(tank.pos) <= b.range()) || self.profile.autofire,
      Mode::Flee => true,
      Mode::Mend => !self.mend_own || self.profile.autofire,
      _ => self.profile.autofire,
    };
  }

  fn fight_desire(&self, tank: &TankData, b: &Ballistics, hp: f32) -> Vec2 {
    let Some(t) = self.target else { return Vec2::ZERO };
    let (dir, d) = tank.dir_dist_to(t.pos);
    let screen = View::rect(tank.pos, tank.fov.actual()).height() * 0.5;
    let mut preferred = (b.range() * Self::class_range(tank.traits.tags)).clamp(350.0, screen * 0.9);
    if t.hp < 0.35 && hp > 0.5 {
      preferred *= 0.65;
    }
    let radial = ((d - preferred) / preferred).clamp(-1.0, 1.0);
    let strafe = dir.perp() * self.strafe * self.profile.by_skill(0.55, 0.9);
    let mut wary = Vec2::ZERO;
    for (other, th) in self.senses.tanks.iter().zip(&self.senses.threats) {
      if other.id != t.id && th.level > 0.0 {
        wary += (tank.pos - other.pos) / th.dist * th.level.min(1.5);
      }
    }
    (dir * radial + strafe + wary * 0.6).clamp_length(1.0)
  }

  fn crowd_push(&self, pos: Vec2) -> Vec2 {
    let mut away = Vec2::ZERO;
    for t in self.senses.tanks.iter().chain(&self.senses.allies) {
      let r = pos - t.pos;
      let d = r.length().max(1.0);
      away += r / d / (d / 600.0 + 0.5);
    }
    away
  }

  fn flee_desire(&self, tank: &TankData, bounds: &Rect, range: f32) -> Vec2 {
    let pos = tank.pos;
    let mut away = Vec2::ZERO;
    for t in &self.senses.tanks {
      if t.invulnerable {
        continue;
      }
      let r = pos - t.pos;
      let d = r.length().max(1.0);
      if d < range * 1.3 {
        away += r / d / (d / 500.0 + 0.5);
      }
    }
    if away == Vec2::ZERO
      && let Some(foe) = self.foe
    {
      away = pos - foe.pos;
    }
    let away = (away.normalized() + Steer::wall_pull(pos, bounds)).normalized();
    (away + away.perp() * self.strafe * 0.35).normalized()
  }

  fn explore_desire(&mut self, tank: &TankData, bounds: &Rect, rng: &mut impl Rng) -> Vec2 {
    if self.heading_in <= 0.0 {
      self.heading = self.heading.rotate(Angle::radians(rng.random_range(-1.1..1.1)));
      self.heading_in = rng.random_range(2.0..6.0);
    }
    let crowd = self.crowd_push(tank.pos) * Self::CROWD_PUSH;
    self.heading = (self.heading + Steer::wall_pull(tank.pos, bounds) + crowd).normalized();
    self.heading * 0.9
  }

  pub(super) fn act(&mut self, tank: &mut TankData, σ: &Step) {
    let pos = tank.pos;
    let dt = σ.dt;
    let b = Ballistics::of(tank, dt);
    let ticks = self.since_think / dt.max(1e-3);
    let focus = match self.mode {
      Mode::Flee => self.foe,
      Mode::Fight | Mode::Farm | Mode::Siege => self.target,
      Mode::Mend if !self.mend_own => self.target,
      _ => None,
    };
    let stress = self.recent_damage * 4.0 + if self.mode == Mode::Flee { 0.5 } else { 0.0 };

    let (desired, rate, dist, radius) = match focus {
      Some(t) => {
        let seen = t.pos + t.vel * ticks;
        let lead = (self.profile.by_skill(0.55, 1.0) + self.lead_bias).max(0.0);
        let (point, _) = b.lead(pos, seen, t.vel * lead);
        let to = point - pos;
        let rel = t.vel - tank.vel - self.steer.keys * tank.acceleration.actual();
        let rate = to.perp().dot(rel) / to.length_squared().max(1.0) / dt.max(1e-3);
        (to.angle(), rate * self.profile.by_skill(0.6, 1.0), to.length(), t.radius)
      }
      None if self.steer.keys != Vec2::ZERO => (self.steer.keys.angle(), 0.0, 400.0, 0.0),
      None => (self.aim.angle, 0.0, 400.0, 0.0),
    };

    let noise = Aim::noise(&self.profile, dist, stress) * self.aim.wobble(self.clock);
    self.aim.track(desired + noise, rate, dt, &self.profile);

    let fire = self.fire_intent
      && (focus.is_none() || self.profile.autofire || self.aim.on_target(desired, dist, radius, &self.profile));
    let aim = Vec2::from_angle(Angle::radians(self.aim.angle)) * dist.clamp(120.0, 900.0);
    tank.set_input(self.steer.keys, aim, fire, false);
  }
}
