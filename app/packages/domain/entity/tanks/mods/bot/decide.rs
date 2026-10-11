use super::super::Dominator;
use super::super::ballistics::Ballistics;
use super::{BotAI, Mode, Threat, Track};
use crate::entity::bullets::mods::Mend;
use engine::meta::tank_module::*;
use rand::Rng;

impl BotAI {
  pub(super) fn think(&mut self, tank: &TankData, σ: &Step, world: &Perception, rng: &mut impl Rng) {
    let pos = tank.pos;
    let id = tank.id;
    let view = View::rect(pos, tank.fov.actual());

    let team = tank.team;
    let sheltered = |t: &SeenTank| σ.bases.iter().any(|b| b.shelters(t.team) && b.area.contains(t.pos));
    let post = |t: &SeenTank| σ.bases.iter().any(|b| b.holder == Some(t.id));
    let senses = &mut self.senses;
    senses.tanks.clear();
    senses.tanks.extend(
      world.tanks_in(view).filter(|t| t.id != id && !post(t) && !t.team.allied(team) && !sheltered(t)).copied(),
    );
    senses.allies.clear();
    senses.allies.extend(world.tanks_in(view).filter(|t| t.id != id && !post(t) && t.team.allied(team)).copied());
    senses.posts.clear();
    senses.holdings.clear();
    for held in world.tanks_in(*σ.bounds).filter(|t| post(t)) {
      let list = if held.team.allied(team) { &mut senses.holdings } else { &mut senses.posts };
      list.push(*held);
    }
    let veteran = |t: &SeenTank| t.id != id && t.ranked && t.level >= Self::SUPPORT_LEVEL && t.team.allied(team);
    senses.veterans = world.tanks_in(*σ.bounds).filter(|t| veteran(t)).count() as u32;
    senses.home = σ.bases.iter().find(|b| b.shelters(team)).map(|b| b.area.center());
    senses.squads.clear();
    for post in &senses.posts {
      let rally = Rect::squarec(post.pos, (Dominator::SIGHT + Self::RALLY_GAP * 2.0) * 2.0);
      let squad = world.tanks_in(rally).filter(|t| t.id != id && t.ranked && t.team.allied(team)).count();
      senses.squads.push(squad as u32);
    }
    senses.hostile.clear();
    senses.hostile.extend(σ.bases.iter().filter(|b| b.guards_against(team)).map(|b| b.area));
    senses.shapes.clear();
    senses.shapes.extend(world.shapes_in(view).copied());
    let notice = self.profile.by_skill(0.55, 0.95) as f64;
    senses.bullets.clear();
    senses.bullets.extend(
      world
        .bullets_in(Rect::squarec(pos, Self::THREAT_RADIUS * 2.0))
        .filter(|b| !b.tags.has(Mend::PICKUP) && b.owner_id != id && !b.team.allied(team) && rng.random_bool(notice))
        .copied(),
    );
    senses.pickups.clear();
    senses.pickups.extend(
      world.bullets_in(Rect::squarec(pos, Self::PICKUP_REACH * 2.0)).filter(|b| b.tags.has(Mend::PICKUP)).copied(),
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
    if self.mode != Mode::Siege {
      let senses = &mut self.senses;
      senses.hostile.extend(senses.posts.iter().map(|p| Rect::squarec(p.pos, Dominator::SIGHT * 2.0)));
    }
    self.plan(tank, σ, &b, hp, rng);
  }

  fn decide(&mut self, tank: &TankData, b: &Ballistics, hp: f32, dt: f32, rng: &mut impl Rng) {
    self.check_siege(hp);
    let pos = tank.pos;
    let calm = self.recent_damage < 0.02
      && self
        .senses
        .tanks
        .iter()
        .all(|t| t.invulnerable || t.pos.distance_squared(pos) > Self::CALM_RADIUS * Self::CALM_RADIUS);

    if let Some(foe) = self.flee_from(b.range(), hp, tank.level) {
      self.enter(Mode::Flee);
      self.foe = Some(foe);
      self.target = None;
      return;
    }
    if let Some(pickup) = self.pick_pickup(tank, hp) {
      self.enter(Mode::Mend);
      self.mend_own = pickup.owner_id == tank.id;
      self.target = Some(Track::from(&pickup));
      return;
    }
    if self.mode == Mode::Idle && self.idle_for > 0.0 && calm {
      return;
    }
    if let Some(enemy) = self.pick_enemy(b.range(), tank.level) {
      self.enter(Mode::Fight);
      self.aim_at(enemy, rng);
      return;
    }
    if let Some(post) = self.pick_ward(tank, hp) {
      self.enter(Mode::Defend);
      self.target = Some(post);
      return;
    }
    if let Some(post) = self.pick_post(tank, hp) {
      self.enter(Mode::Siege);
      self.aim_at(post, rng);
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
    let senses = &self.senses;
    let seen = match self.mode {
      Mode::Fight => senses.tanks.iter().find(|x| x.id == t.id).map(Track::from),
      Mode::Farm => senses.shapes.iter().find(|x| x.id == t.id).map(Track::from),
      Mode::Mend => senses.pickups.iter().find(|x| x.id == t.id).map(Track::from),
      Mode::Siege => senses.posts.iter().find(|x| x.id == t.id).map(Track::from),
      Mode::Defend => senses.holdings.iter().find(|x| x.id == t.id).map(Track::from),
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

  fn flee_from(&self, range: f32, hp: f32, level: u8) -> Option<Track> {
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

    let brave = 1.4 + self.profile.aggression * Self::boldness(level) * 0.9;
    let hurt = hp < self.profile.caution;
    let outclassed = th.ratio > brave && th.dist < range * 0.8;
    let overwhelmed = pressure > brave * 1.5;
    let swarmed = (aimers >= 2 && hp < 0.75) || (near >= 3 && hp < 0.6);
    let committed = self.mode == Mode::Flee && self.mode_time < 2.5 && pressure > 0.6;
    (hurt || outclassed || overwhelmed || swarmed || committed).then(|| Track::from(&self.senses.tanks[i]))
  }

  fn pick_enemy(&self, range: f32, level: u8) -> Option<Track> {
    let reach = range.max(900.0) * 1.1;
    let current = if self.mode == Mode::Fight { self.target.map(|t| t.id) } else { None };
    let grudge = self.grudge.map(|(id, left)| (id, left / self.grudge_span()));
    let bold = Self::boldness(level);
    let aggression = self.profile.aggression * bold;

    let mut best: Option<(f32, &SeenTank)> = None;
    for (t, th) in self.senses.tanks.iter().zip(&self.senses.threats) {
      if t.invulnerable || th.dist > reach {
        continue;
      }
      let mut score = aggression * (1.25 - th.dist / reach) / th.ratio.max(0.5).sqrt();
      let hurt = t.health / t.max_health.max(1.0);
      if th.aiming {
        score += (0.4 + 0.3 * th.ratio.min(2.0)) * bold;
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

  pub(super) fn exposed(&self, pos: Vec2) -> bool {
    self.senses.hostile.iter().any(|zone| zone.contains(pos))
      || self.senses.posts.iter().any(|p| p.pos.distance_squared(pos) < Dominator::SIGHT * Dominator::SIGHT)
  }

  fn pick_pickup(&self, tank: &TankData, hp: f32) -> Option<SeenBullet> {
    if hp >= Self::HURT {
      return None;
    }
    let danger = Self::PICKUP_DANGER * Self::PICKUP_DANGER;
    let guarded = |p: &SeenBullet| self.senses.tanks.iter().any(|t| t.pos.distance_squared(p.pos) < danger);
    self
      .senses
      .pickups
      .iter()
      .filter(|p| !self.exposed(p.pos) && !guarded(p))
      .map(|p| (p, p.pos.distance(tank.pos)))
      .filter(|&(_, d)| d < Self::PICKUP_REACH)
      .min_by(|a, b| a.1.total_cmp(&b.1))
      .map(|(p, _)| *p)
  }
}
