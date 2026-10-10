use super::ballistics::Ballistics;
use super::{BotAI, Mode, Threat, Track};
use engine::meta::tank_module::*;
use rand::Rng;

impl BotAI {
  pub(super) fn think(&mut self, tank: &TankData, σ: &Step, world: &Perception, rng: &mut impl Rng) {
    let pos = tank.pos;
    let id = tank.id;
    let view = View::rect(pos, tank.fov.actual());

    let team = tank.team;
    let sheltered = |t: &SeenTank| σ.bases.iter().any(|b| Some(b.team) == t.team && b.area.contains(t.pos));
    self.senses.tanks.clear();
    self
      .senses
      .tanks
      .extend(world.tanks_in(view).filter(|t| t.id != id && !t.team.allied(team) && !sheltered(t)).copied());
    self.senses.hostile.clear();
    self.senses.hostile.extend(σ.bases.iter().filter(|b| b.guards_against(team)).map(|b| b.area));
    self.senses.shapes.clear();
    self.senses.shapes.extend(world.shapes_in(view).copied());
    let notice = self.profile.by_skill(0.55, 0.95) as f64;
    self.senses.bullets.clear();
    self.senses.bullets.extend(
      world
        .bullets_in(Rect::squarec(pos, Self::THREAT_RADIUS * 2.0))
        .filter(|b| b.owner_id != id && !b.team.allied(team) && rng.random_bool(notice))
        .copied(),
    );

    let b = Ballistics::of(tank, σ.dt);
    let hp = tank.health / tank.max_health.actual().max(1.0);

    self.refresh_target(rng);
    self.refresh_grudge(tank);
    self.assess(tank, b.range(), hp);

    self.decide(tank, &b, hp, σ.dt, rng);
    if self.mode != Mode::Flee {
      self.foe = None;
    }
    self.plan(tank, σ, &b, hp, rng);
  }

  fn decide(&mut self, tank: &TankData, b: &Ballistics, hp: f32, dt: f32, rng: &mut impl Rng) {
    let pos = tank.pos;
    let calm = self.recent_damage < 0.02
      && self
        .senses
        .tanks
        .iter()
        .all(|t| t.invulnerable || t.pos.distance_squared(pos) > Self::CALM_RADIUS * Self::CALM_RADIUS);

    if let Some(foe) = self.flee_from(b.range(), hp) {
      self.enter(Mode::Flee);
      self.foe = Some(foe);
      self.target = None;
      return;
    }
    if self.mode == Mode::Idle && self.idle_for > 0.0 && calm {
      return;
    }
    if let Some(enemy) = self.pick_enemy(b.range()) {
      self.enter(Mode::Fight);
      self.aim_at(enemy, rng);
      return;
    }
    if self.mode == Mode::Farm && self.target.is_none() && self.retarget_in > 0.0 {
      return;
    }
    if let Some(shape) = self.pick_shape(tank, b, dt) {
      self.enter(Mode::Farm);
      self.aim_at(shape, rng);
      return;
    }
    self.target = None;
    if calm && rng.random_bool(((1.0 - self.profile.attention) * 0.02) as f64) {
      self.enter(Mode::Idle);
      self.idle_for = rng.random_range(1.0..4.0);
    } else {
      self.enter(Mode::Explore);
    }
  }

  fn refresh_target(&mut self, rng: &mut impl Rng) {
    let Some(t) = self.target else { return };
    let seen = match self.mode {
      Mode::Fight => self.senses.tanks.iter().find(|x| x.id == t.id).map(Track::from),
      Mode::Farm => self.senses.shapes.iter().find(|x| x.id == t.id).map(Track::from),
      _ => None,
    };
    if seen.is_none() && self.mode == Mode::Farm && rng.random_bool(0.6) {
      self.retarget_in = rng.random_range(0.15..0.6) * self.profile.by_skill(1.4, 0.7);
    }
    self.target = seen;
  }

  fn refresh_grudge(&mut self, tank: &TankData) {
    let Some(by) = tank.last_hit_by else { return };
    if tank.t_since_hit <= self.since_think + 1e-3 && self.senses.tanks.iter().any(|t| t.id == by) {
      self.grudge = Some((by, self.grudge_span()));
    }
  }

  fn grudge_span(&self) -> f32 {
    self.profile.aggression * 11.0 + 4.0
  }

  fn assess(&mut self, tank: &TankData, range: f32, hp: f32) {
    let me = Self::power(tank.level, hp);
    let reach = range * 1.2;
    self.senses.threats.clear();
    for t in &self.senses.tanks {
      let to_me = tank.pos - t.pos;
      let dist = to_me.length().max(1.0);
      let cone = Self::AIM_CONE + (tank.bbox.radius + 20.0).atan2(dist);
      let aiming = t.firing && Angle::wrap(to_me.angle() - t.aim).abs() < cone;
      let ratio = Self::power(t.level, t.health / t.max_health.max(1.0)) / me;
      let proximity = (1.0 - dist / reach).max(0.0);
      let level = if t.invulnerable { 0.0 } else { ratio * proximity * if aiming { 2.0 } else { 0.6 } };
      self.senses.threats.push(Threat { level, ratio, dist, aiming });
    }
  }

  fn flee_from(&self, range: f32, hp: f32) -> Option<Track> {
    let reach = range * 1.15;
    let mut worst: Option<(f32, usize)> = None;
    let (mut pressure, mut aimers, mut near) = (0.0, 0, 0);
    for (i, (t, th)) in self.senses.tanks.iter().zip(&self.senses.threats).enumerate() {
      if t.invulnerable || th.dist > reach {
        continue;
      }
      pressure += th.level;
      aimers += usize::from(th.aiming);
      near += 1;
      if worst.is_none_or(|(w, _)| th.level > w) {
        worst = Some((th.level, i));
      }
    }
    let (_, i) = worst?;
    let th = self.senses.threats[i];

    let brave = 1.4 + self.profile.aggression * 0.9;
    let hurt = hp < self.profile.caution;
    let outclassed = th.ratio > brave && th.dist < range * 0.8;
    let overwhelmed = pressure > brave * 1.5;
    let swarmed = (aimers >= 2 && hp < 0.75) || (near >= 3 && hp < 0.6);
    let committed = self.mode == Mode::Flee && self.mode_time < 2.5 && pressure > 0.6;
    (hurt || outclassed || overwhelmed || swarmed || committed).then(|| Track::from(&self.senses.tanks[i]))
  }

  fn pick_enemy(&self, range: f32) -> Option<Track> {
    let reach = range.max(900.0) * 1.1;
    let current = if self.mode == Mode::Fight { self.target.map(|t| t.id) } else { None };
    let grudge = self.grudge.map(|(id, left)| (id, left / self.grudge_span()));
    let aggression = self.profile.aggression;

    let mut best: Option<(f32, &SeenTank)> = None;
    for (t, th) in self.senses.tanks.iter().zip(&self.senses.threats) {
      if t.invulnerable || th.dist > reach {
        continue;
      }
      let mut score = aggression * (1.25 - th.dist / reach) / th.ratio.max(0.5).sqrt();
      let hurt = t.health / t.max_health.max(1.0);
      if th.aiming {
        score += 0.4 + 0.3 * th.ratio.min(2.0);
      } else if t.firing && hurt < 0.6 {
        score += 0.35 * aggression;
      }
      if hurt < 0.35 {
        score *= 1.3;
      }
      if let Some((id, fade)) = grudge
        && id == t.id
      {
        score += 0.6 * fade;
      }
      if Some(t.id) == current {
        score *= 1.25;
      }
      if best.is_none_or(|(s, _)| score > s) {
        best = Some((score, t));
      }
    }
    let (score, t) = best?;
    let threshold = if current.is_some() { 0.25 } else { 0.42 };
    (score > threshold).then(|| Track::from(t))
  }

  fn pick_shape(&self, tank: &TankData, b: &Ballistics, dt: f32) -> Option<Track> {
    let pos = tank.pos;
    let dps = (tank.shot.damage / tank.cadence.actual().max(0.05)).max(1.0);
    let speed = Ballistics::top_speed(tank.acceleration.actual()) / dt.max(1e-3);
    let reach = b.range() * 0.55;
    let patience = self.profile.attention * 60.0 + 10.0;
    let current = if self.mode == Mode::Farm { self.target.map(|t| t.id) } else { None };

    let mut best: Option<(f32, &SeenShape)> = None;
    for s in &self.senses.shapes {
      let ttk = s.health / dps;
      if ttk > patience {
        continue;
      }
      let travel = (s.pos.distance(pos) - reach).max(0.0) / speed;
      let mut value = s.xp as f32 / (ttk + travel + 0.8);
      let crowded = self
        .senses
        .tanks
        .iter()
        .any(|t| !t.invulnerable && t.pos.distance_squared(s.pos) < Self::CROWDED_SHAPE * Self::CROWDED_SHAPE);
      if crowded {
        value *= 0.35;
      }
      if Some(s.id) == current {
        value *= 1.35;
      }
      if best.is_none_or(|(v, _)| value > v) {
        best = Some((value, s));
      }
    }
    best.map(|(_, s)| Track::from(s))
  }
}
