pub mod cannon;
pub mod factory;
mod fire;
mod progress;
pub mod turret;
pub use progress::StatLevel;

use super::{
  Entity,
  bullet::{Owner, ShotProfile},
  shape::ShapeData,
};
use crate::types::{Angle, Incr, MouseInput, Paint, Radians, Team, Vec2};
use factory::TankTraits;

use crate::entity::Contact;
use crate::world::sim::Effects;
use module::{Outcome, TankModule};
#[non_exhaustive]
pub struct Tank {
  pub(crate) data: TankData,
  modules: Vec<Box<dyn TankModule>>,
  pub(crate) cannons: Vec<cannon::Cannon>,
}
impl Tank {
  pub(crate) fn input(&mut self, new_dir: Vec2, aim: Vec2, left: bool, right: bool, auto: bool) {
    self.data.set_input(new_dir, aim, left, right);
    self.data.i_auto = auto;
  }

  pub(crate) fn touch(&mut self, shape: &ShapeData, fx: &mut Effects) -> Contact {
    let data = &self.data;
    self.modules.iter_mut().map(|m| m.touch(data, shape, fx)).max().unwrap_or(Contact::Hit)
  }

  pub fn owner(&self) -> Owner {
    Owner {
      id: self.id,
      team: self.team,
      pos: self.pos,
      radius: self.bbox.radius,
      mouse: self.i_mouse,
      auto: self.i_auto,
    }
  }

  pub fn set_team(&mut self, team: Option<Team>) -> bool {
    if team.is_some() && !self.traits.teams {
      return false;
    }
    self.team = team;
    self.paint = team.map_or(self.traits.paint.unwrap_or(Paint::Auto), Paint::Team);
    true
  }

  pub(crate) fn on_dead(&mut self, killer: Option<Team>) -> Outcome {
    let data = &self.data;
    self
      .modules
      .iter_mut()
      .map(|m| m.on_dead(data, killer))
      .find(|outcome| *outcome != Outcome::Die)
      .unwrap_or(Outcome::Die)
  }

  pub(crate) fn revive(&mut self) {
    self.health = self.max_health.actual();
    self.t_invulnerable = 0.0;
    self.last_hit_by = None;
  }

  pub(crate) fn heal(&mut self, amount: f32) {
    if !self.is_dead() {
      self.health = (self.health + amount).min(self.max_health.actual());
    }
  }

  pub(crate) fn set_health(&mut self, health: f32) {
    self.health = health.clamp(1.0, self.max_health.actual());
  }

  #[inline]
  pub fn cannons(&self) -> &[cannon::Cannon] {
    &self.cannons
  }
}
impl Tank {
  pub fn add_module(&mut self, m: fn() -> Box<dyn TankModule>) {
    self.modules.push(m());
  }

  pub fn prepend_module(&mut self, m: Box<dyn TankModule>) {
    self.modules.insert(0, m);
  }

  pub(crate) fn take_persistent(&mut self) -> Vec<Box<dyn TankModule>> {
    let (taken, kept) = std::mem::take(&mut self.modules).into_iter().partition(|m| m.persistent());
    self.modules = kept;
    taken
  }

  pub(crate) fn adopt(&mut self, modules: Vec<Box<dyn TankModule>>) {
    self.modules.splice(0..0, modules);
  }
}

#[non_exhaustive]
pub struct TankData {
  pub base: Entity,
  pub name: String,
  pub mid: u16,
  pub traits: TankTraits,
  pub team: Option<Team>,

  pub base_radius: f32,
  pub fov: Incr<f32>,

  pub acceleration: Incr<f32>,

  pub xp: u32,
  pub level: u8,
  pub stat_points: u8,
  pub stats: Vec<StatLevel>,
  pub kills: u32,

  // cannons
  pub cadence: Incr<f32>, // reload time (s)
  pub cooldown1: f32,     // (s) time remaining in current firing cycle
  pub shot_mask: u8,      // bit0: primary half fired, bit1: secondary half fired
  pub turrets: Vec<turret::Turret>,

  pub shot: ShotProfile,

  // user input
  pub i_dir: Vec2,
  pub i_angle: Angle<Radians>,
  pub i_aim: Vec2,
  pub i_mouse: MouseInput,
  pub i_auto: bool,
  pub requests: TankRequests,
  pub claimed: u16,

  pub last_hit_by: Option<u32>,

  // timers
  pub t_shoot: f32,
  pub t_invulnerable: f32,
  pub t_since_hit: f32,
  pub t_since_damage: f32,
}
impl TankData {
  #[inline]
  pub fn scale(&self) -> f32 {
    self.bbox.radius / self.base_radius.max(1.0)
  }

  pub fn set_input(&mut self, dir: Vec2, aim: Vec2, left: bool, right: bool) {
    self.i_dir = dir.normalized();
    if aim.length_squared() > 0.0 {
      self.i_angle = Angle::radians(aim.angle());
    }
    self.i_aim = aim;
    self.i_mouse.left = left;
    self.i_mouse.right = right;
    self.i_mouse.pos = self.pos + aim;
  }

  pub(crate) fn mark_hit(&mut self, by: Option<u32>) {
    if by != Some(self.id) {
      self.last_hit_by = by;
      self.t_since_hit = 0.0;
    }
  }
}

#[derive(Clone, Copy, Default)]
pub struct TankRequests {
  pub upgrade: Option<u8>,
  pub evolve: Option<u16>,
}

// =
mod traits {
  use crate::entity::*;
  use crate::world::sim::Ctx;

  impl Updatable for Tank {
    type Ctx<'a> = Ctx<'a>;
    fn update(&mut self, ctx: &mut Ctx<'_>) {
      let σ = ctx.σ;
      self.i_mouse.pos = self.pos + self.i_aim;
      self.cooldown1 = (self.cooldown1 - σ.dt).max(0.0);
      for t in &mut self.data.turrets {
        t.cooldown = (t.cooldown - σ.dt).max(0.0);
      }
      self.t_shoot = (self.t_shoot - σ.dt).max(0.0);
      self.t_invulnerable = (self.t_invulnerable - σ.dt).max(0.0);
      self.t_since_hit += σ.dt;
      self.t_since_damage += σ.dt;

      self.modules.retain_mut(|m| m.on_update(&mut self.data, ctx).keep());

      if let Some(stat) = self.requests.upgrade.take() {
        self.upgrade_stat(stat);
      }
      if self.t_invulnerable > 0.0 && (self.i_mouse.left || self.i_dir != crate::types::Vec2::ZERO) {
        self.t_invulnerable = 0.0;
      }

      self.pos = σ.bounds.clamp_circle(self.pos, self.bbox.radius + 1.0);

      for c in &mut self.cannons {
        c.update(σ.dt);
      }
    }
  }

  impl Physics for Tank {
    fn entity(&self) -> &super::Entity {
      &self.base
    }

    fn entity_mut(&mut self) -> &mut super::Entity {
      &mut self.base
    }

    fn hit(&mut self, damage: f32) {
      if self.t_invulnerable > 0.0 {
        return;
      }
      for m in &mut self.modules {
        m.on_hit(&mut self.data, damage);
      }
      if damage > 0.0 && !self.is_dead() {
        self.t_since_damage = 0.0;
      }
    }
  }

  impl CollideWith<Tank> for Tank {
    const PAIR_DMG_FACTOR: f32 = 6.0;
  }

  impl CollideWith<Shape> for Tank {
    const PAIR_DMG_FACTOR: f32 = 4.0;
  }
}

//
pub mod module {
  use super::TankData;
  use crate::entity::bullet::BulletData;
  use crate::entity::shape::ShapeData;
  use crate::entity::{Contact, EntityModule, ModuleAction};
  use crate::types::Team;
  use crate::world::sim::{Ctx, Effects};

  pub type ModuleSet = &'static [fn() -> Box<dyn TankModule>];

  pub trait TankModule: Send + Sync {
    fn persistent(&self) -> bool {
      false
    }
    fn pre_shoot(&mut self, _tank: &mut TankData, _bullet: &mut BulletData) {}

    fn on_update(&mut self, _tank: &mut TankData, _ctx: &mut Ctx) -> ModuleAction {
      ModuleAction::Keep
    }
    fn on_hit(&mut self, _tank: &mut TankData, _damage: f32) {}
    fn on_level_up(&mut self, _tank: &mut TankData, _level: u8) {}
    fn touch(&mut self, _tank: &TankData, _shape: &ShapeData, _fx: &mut Effects) -> Contact {
      Contact::Hit
    }
    fn on_dead(&mut self, _tank: &TankData, _killer: Option<Team>) -> Outcome {
      Outcome::Die
    }
  }

  #[derive(Clone, Copy, PartialEq, Eq, Debug)]
  pub enum Outcome {
    Die,
    SetTeam(Option<Team>),
  }

  impl<T: EntityModule> TankModule for T {
    fn on_update(&mut self, base: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
      self.on_update(&mut base.base, ctx.σ)
    }
    fn on_hit(&mut self, base: &mut TankData, damage: f32) {
      self.on_hit(&mut base.base, damage);
    }
  }
}
