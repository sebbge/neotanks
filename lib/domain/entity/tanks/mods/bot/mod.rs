use engine::meta::tank_module::*;
// =========================== //
// ! bot AI by Claude Opus 5

use rand::Rng;

mod act;
mod aim;
mod decide;
mod farm;
mod names;
mod profile;
mod progression;
mod siege;
mod steer;

pub use profile::{BotProfile, Build};

use aim::Aim;
use progression::Progression;
use steer::Steer;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
  Explore,
  Farm,
  Fight,
  Mend,
  Defend,
  Siege,
  Flee,
  Idle,
}

#[derive(Clone, Copy)]
struct Track {
  id: u32,
  pos: Vec2,
  vel: Vec2,
  radius: f32,
  hp: f32,
}
impl From<&SeenTank> for Track {
  fn from(t: &SeenTank) -> Self {
    Self { id: t.id, pos: t.pos, vel: t.vel, radius: t.radius, hp: t.health / t.max_health.max(1.0) }
  }
}
impl From<&SeenBullet> for Track {
  fn from(b: &SeenBullet) -> Self {
    Self { id: b.id, pos: b.pos, vel: b.vel, radius: b.radius, hp: 1.0 }
  }
}
impl From<&SeenShape> for Track {
  fn from(s: &SeenShape) -> Self {
    Self { id: s.id, pos: s.pos, vel: s.vel, radius: s.radius, hp: s.health / s.max_health.max(1.0) }
  }
}

#[derive(Clone, Copy)]
struct Threat {
  level: f32,
  ratio: f32,
  dist: f32,
  aiming: bool,
}

#[derive(Default)]
struct Senses {
  tanks: Vec<SeenTank>,
  allies: Vec<SeenTank>,
  threats: Vec<Threat>,
  shapes: Vec<SeenShape>,
  bullets: Vec<SeenBullet>,
  pickups: Vec<SeenBullet>,
  posts: Vec<SeenTank>,
  squads: Vec<u32>,
  holdings: Vec<SeenTank>,
  veterans: u32,
  home: Option<Vec2>,
  hostile: Vec<Rect>,
}

pub struct BotAI {
  profile: BotProfile,
  clock: f32,
  think_in: f32,
  since_think: f32,
  mode: Mode,
  mode_time: f32,
  target: Option<Track>,
  foe: Option<Track>,
  retarget_in: f32,
  idle_for: f32,
  strafe: f32,
  juke_in: f32,
  heading: Vec2,
  heading_in: f32,
  siege_rest: f32,
  siege_mark: Option<(u32, f32, f32)>,
  engaged: f32,
  lead_bias: f32,
  recent_damage: f32,
  grudge: Option<(u32, f32)>,
  fire_intent: bool,
  aim: Aim,
  steer: Steer,
  progression: Progression,
  senses: Senses,
  mend_own: bool,
}

impl BotAI {
  const THREAT_RADIUS: f32 = 1100.0;
  const DAMAGE_HALF_LIFE: f32 = 3.0;
  const CALM_RADIUS: f32 = 1200.0;
  const AIM_CONE: f32 = 0.45;
  const HURT: f32 = 0.6;
  const PICKUP_REACH: f32 = 1000.0;
  const PICKUP_DANGER: f32 = 600.0;
  const CROWD_PUSH: f32 = 0.6;
  const MATURE_LEVEL: f32 = 30.0;
  const GREEN_BOLDNESS: f32 = 0.35;

  pub fn new(profile: BotProfile) -> Self {
    let mut rng = rand::rng();
    Self {
      think_in: rng.random_range(0.0..profile.reaction.max(0.05)),
      strafe: if rng.random_bool(0.5) { 1.0 } else { -1.0 },
      heading: Vec2::from_angle(Angle::random(&mut rng)),
      aim: Aim::new(&mut rng),
      profile,
      clock: 0.0,
      since_think: 0.0,
      mode: Mode::Explore,
      mode_time: 0.0,
      target: None,
      foe: None,
      retarget_in: 0.0,
      idle_for: 0.0,
      juke_in: 0.0,
      heading_in: 0.0,
      siege_rest: 0.0,
      siege_mark: None,
      engaged: 0.0,
      lead_bias: 0.0,
      recent_damage: 0.0,
      grudge: None,
      fire_intent: false,
      steer: Steer::default(),
      progression: Progression::default(),
      senses: Senses::default(),
      mend_own: false,
    }
  }

  fn enter(&mut self, mode: Mode) {
    if self.mode != mode {
      self.mode = mode;
      self.mode_time = 0.0;
      self.siege_mark = None;
    }
  }

  fn aim_at(&mut self, track: Track, rng: &mut impl Rng) {
    if self.target.is_none_or(|t| t.id != track.id) {
      self.lead_bias = rng.random_range(-0.2..0.2) * (1.0 - self.profile.skill);
      self.engaged = 0.0;
    }
    self.target = Some(track);
  }

  fn boldness(level: u8) -> f32 {
    let growth = ((level as f32 - 1.0) / (Self::MATURE_LEVEL - 1.0)).clamp(0.0, 1.0);
    Self::GREEN_BOLDNESS + (1.0 - Self::GREEN_BOLDNESS) * growth
  }

  fn power(level: u8, hp: f32) -> f32 {
    (1.0 + level as f32 * 0.07) * (0.3 + 0.7 * hp.clamp(0.0, 1.0))
  }

  fn class_range(tags: Tags) -> f32 {
    use crate::entity::tanks::role;
    if tags.has(role::SNIPER) {
      0.7
    } else if tags.has(role::HEAVY) {
      0.45
    } else if tags.has(role::CLOSE) {
      0.33
    } else if tags.has(role::TRAPPER) {
      0.3
    } else {
      0.42
    }
  }
}

impl Default for BotAI {
  fn default() -> Self {
    Self::new(BotProfile::random(&mut rand::rng()))
  }
}

impl TankModule for BotAI {
  fn persistent(&self) -> bool {
    true
  }

  fn on_hit(&mut self, tank: &mut TankData, damage: f32) {
    self.recent_damage += damage / tank.max_health.actual().max(1.0);
  }

  fn on_update(&mut self, tank: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    let world = ctx.world;
    let mut rng = rand::rng();
    let dt = σ.dt;
    self.clock += dt;
    self.since_think += dt;
    self.mode_time += dt;
    self.retarget_in -= dt;
    self.idle_for -= dt;
    self.juke_in -= dt;
    self.heading_in -= dt;
    self.siege_rest -= dt;
    self.recent_damage *= 0.5_f32.powf(dt / Self::DAMAGE_HALF_LIFE);
    self.grudge = self.grudge.map(|(id, left)| (id, left - dt)).filter(|&(_, left)| left > 0.0);
    self.track_engagement(tank, dt);

    self.progression.update(tank, σ, &self.profile, &mut rng);

    self.think_in -= dt;
    if self.think_in <= 0.0 {
      self.think_in = self.profile.reaction * rng.random_range(0.75..1.25);
      self.think(tank, σ, world, &mut rng);
      self.since_think = 0.0;
    }
    self.act(tank, σ);
    ModuleAction::Keep
  }
}
