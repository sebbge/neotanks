use super::super::Dominator;
use super::super::ballistics::Ballistics;
use super::{BotAI, Mode, Track};
use engine::meta::tank_module::*;

impl BotAI {
  const SIEGE_LEVEL: f32 = 30.0;
  const SIEGE_EAGERNESS: f32 = 15.0;
  const SIEGE_NERVE: f32 = 0.2;
  const SIEGE_REST: f32 = 30.0;
  const SIEGE_REACH: f32 = 9000.0;
  const SIEGE_WINDOW: f32 = 20.0;
  const SIEGE_PROGRESS: f32 = 0.05;
  const ASSAULT_RANGE: f32 = 0.6;
  const WARD_ALARM: f32 = 0.9;
  const WARD_REACH: f32 = 9000.0;
  const WARD_RING: f32 = 600.0;
  const SQUAD: u32 = 3;
  pub(super) const RALLY_GAP: f32 = 350.0;
  const RALLY_PATIENCE: f32 = 15.0;
  pub(super) const SUPPORT_LEVEL: u8 = 20;

  pub(super) fn check_siege(&mut self, hp: f32) {
    if self.mode == Mode::Siege && (self.shaken(hp) || self.stalled() || !self.progressing()) {
      self.siege_rest = Self::SIEGE_REST;
    }
  }

  pub(super) fn pick_post(&self, tank: &TankData, hp: f32) -> Option<Track> {
    if self.siege_rest > 0.0 || self.shaken(hp) {
      return None;
    }
    let veteran = tank.level as f32 >= Self::SIEGE_LEVEL - Self::SIEGE_EAGERNESS * self.profile.aggression
      && self.senses.veterans + 1 >= Self::SQUAD;
    let supports = |squad: u32| tank.level >= Self::SUPPORT_LEVEL && squad + 1 >= Self::SQUAD;
    let current = if self.mode == Mode::Siege { self.target.map(|t| t.id) } else { None };
    let home = self.senses.home;
    let cost = |p: &SeenTank, squad: u32| {
      let neutral = if p.team.is_none() { 0.7 } else { 1.0 };
      let sticky = if Some(p.id) == current { 0.6 } else { 1.0 };
      p.pos.distance(home.unwrap_or(tank.pos)) * neutral * sticky / (1.0 + squad as f32 * 0.5)
    };
    self
      .senses
      .posts
      .iter()
      .zip(self.senses.squads.iter().copied())
      .filter(|&(p, squad)| (veteran || supports(squad)) && p.pos.distance(tank.pos) < Self::SIEGE_REACH)
      .min_by(|a, b| cost(a.0, a.1).total_cmp(&cost(b.0, b.1)))
      .map(|(p, _)| Track::from(p))
  }

  pub(super) fn pick_ward(&self, tank: &TankData, hp: f32) -> Option<Track> {
    if hp < self.profile.caution + Self::SIEGE_NERVE {
      return None;
    }
    let current = if self.mode == Mode::Defend { self.target.map(|t| t.id) } else { None };
    let alarm = |p: &SeenTank| if Some(p.id) == current { 1.0 } else { Self::WARD_ALARM };
    self
      .senses
      .holdings
      .iter()
      .filter(|p| p.health < p.max_health * alarm(p))
      .map(|p| (p, p.pos.distance(tank.pos)))
      .filter(|&(_, d)| d < Self::WARD_REACH)
      .min_by(|a, b| a.1.total_cmp(&b.1))
      .map(|(p, _)| Track::from(p))
  }

  pub(super) fn siege_desire(&self, tank: &TankData, b: &Ballistics) -> Vec2 {
    let Some(post) = self.target else { return Vec2::ZERO };
    let (dir, d) = tank.dir_dist_to(post.pos);
    if self.squad_at(post.id) + 1 < Self::SQUAD {
      let side = (self.senses.home.unwrap_or(tank.pos) - post.pos).normalized();
      let rally = post.pos + side * (Dominator::SIGHT + post.radius + Self::RALLY_GAP);
      let (to, gap) = tank.dir_dist_to(rally);
      return to * (gap / Self::RALLY_GAP).min(1.0);
    }
    let reach =
      (b.range() * Self::ASSAULT_RANGE).min(Dominator::SIGHT * 0.8).max(post.radius + tank.bbox.radius + 200.0);
    let radial = ((d - reach) / reach).clamp(-1.0, 1.0);
    (dir * radial + dir.perp() * self.strafe * self.profile.by_skill(0.55, 0.9)).clamp_length(1.0)
  }

  pub(super) fn guard_desire(&self, tank: &TankData) -> Vec2 {
    let Some(post) = self.target else { return Vec2::ZERO };
    let (dir, d) = tank.dir_dist_to(post.pos);
    let radial = ((d - post.radius - Self::WARD_RING) / Self::WARD_RING).clamp(-1.0, 1.0);
    (dir * radial + dir.perp() * self.strafe * 0.5).clamp_length(1.0)
  }

  fn shaken(&self, hp: f32) -> bool {
    hp < self.profile.caution + Self::SIEGE_NERVE
  }

  fn stalled(&self) -> bool {
    self.mode_time > Self::RALLY_PATIENCE && self.target.is_none_or(|post| self.squad_at(post.id) + 1 < Self::SQUAD)
  }

  fn progressing(&mut self) -> bool {
    let Some(post) = self.target.filter(|post| self.squad_at(post.id) + 1 >= Self::SQUAD) else {
      self.siege_mark = None;
      return true;
    };
    match self.siege_mark {
      Some((id, _, since)) if id == post.id && self.mode_time - since < Self::SIEGE_WINDOW => true,
      Some((id, hp, _)) if id == post.id && post.hp > hp - Self::SIEGE_PROGRESS => false,
      _ => {
        self.siege_mark = Some((post.id, post.hp, self.mode_time));
        true
      }
    }
  }

  fn squad_at(&self, post: u32) -> u32 {
    self.senses.posts.iter().zip(&self.senses.squads).find(|(p, _)| p.id == post).map_or(0, |(_, &squad)| squad)
  }
}
