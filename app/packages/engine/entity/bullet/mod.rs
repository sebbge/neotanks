use super::Contact;
use super::Entity;
use crate::types::{Angle, Incr, MouseInput, Radians, Tags, Team, Vec2};
use crate::world::sim::{Effects, Perception, Step};

use module::BulletModule;
#[non_exhaustive]
pub struct Bullet {
  pub(crate) data: BulletData,
  modules: Vec<Box<dyn BulletModule>>,
}
impl Bullet {
  #[inline]
  pub fn claimed(&self) -> bool {
    self.data.slot == Some(Slot::Claimed)
  }

  pub fn add_module(&mut self, m: fn() -> Box<dyn BulletModule>) {
    self.modules.push(m());
  }

  pub(crate) fn touch(&mut self, by: Toucher, fx: &mut Effects) -> Contact {
    let data = &mut self.data;
    self.modules.iter_mut().map(|m| m.touch(data, by, fx)).max().unwrap_or(Contact::Hit)
  }
}

#[non_exhaustive]
pub struct BulletData {
  pub base: Entity,
  pub owner_id: u32,
  pub team: Option<Team>,
  pub weak: bool,
  pub tags: Tags,
  pub speed: Incr<f32>,
  pub dir: Vec2,
  pub spread: f32,
  pub kickback: f32,
  pub angle: Angle<Radians>,

  pub(crate) slot: Option<Slot>,
  pub(crate) owner_mid: u16,

  pub age: f32,
  pub(crate) max_age: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Slot {
  Cannon(u8),
  Claimed,
}

impl BulletData {
  pub fn launch(&mut self) {
    use rand::Rng;
    let random = rand::rng().random_range(0.0..1.0) * self.spread;
    self.base.vel = self.dir * (self.speed.actual() + factory::BulletModel::BURST - random);
  }
}

#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Owner {
  pub id: u32,
  pub team: Option<Team>,
  pub pos: Vec2,
  pub radius: f32,
  pub mouse: MouseInput,
  pub auto: bool,
}

#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Toucher {
  pub tank: Option<u32>,
  pub team: Option<Team>,
}

#[non_exhaustive]
pub struct BulletCtx<'a> {
  pub σ: &'a Step<'a>,
  pub world: &'a Perception,
  pub fx: &'a mut Effects,
  pub owner: Option<Owner>,
}

#[derive(Clone, Copy, Default)]
pub struct ShotProfile {
  pub initial_speed: f32,
  pub speed: f32,
  pub damage: f32,
  pub health: f32,
  pub max_age: f32,
}
impl ShotProfile {
  pub fn of(bullet: &BulletData) -> Self {
    Self {
      initial_speed: bullet.base.vel.length(),
      speed: bullet.speed.actual(),
      damage: bullet.base.damage.actual(),
      health: bullet.base.max_health.actual(),
      max_age: bullet.max_age,
    }
  }
}

//=
mod traits {
  use super::BulletCtx;
  use crate::entity::*;

  impl Updatable for Bullet {
    type Ctx<'a> = BulletCtx<'a>;
    fn update(&mut self, ctx: &mut BulletCtx<'_>) {
      let σ = ctx.σ;
      self.data.age += σ.dt;

      self.modules.retain_mut(|m| m.on_update(&mut self.data, ctx).keep());

      if self.data.age >= self.data.max_age || !σ.bounds.contains(self.data.pos) {
        self.health = 0.0;
      }
    }
  }

  impl Physics for Bullet {
    fn entity(&self) -> &super::Entity {
      &self.base
    }
    fn entity_mut(&mut self) -> &mut super::Entity {
      &mut self.base
    }

    fn hit(&mut self, damage: f32) {
      for m in &mut self.modules {
        m.on_hit(&mut self.data, damage);
      }
    }
  }

  impl CollideWith<Tank> for Bullet {
    const PAIR_DMG_FACTOR: f32 = 1.0;
  }

  impl CollideWith<Shape> for Bullet {
    const PAIR_DMG_FACTOR: f32 = 1.0;
  }

  impl CollideWith<Bullet> for Bullet {
    const PAIR_DMG_FACTOR: f32 = 0.25;
  }
}

//
pub mod factory;
pub mod module {
  use super::{BulletCtx, BulletData, Toucher};
  use crate::entity::{Contact, EntityModule, ModuleAction};
  use crate::world::sim::Effects;

  pub trait BulletModule: Send + Sync {
    fn on_create(&mut self, _bullet: &mut BulletData) {}
    fn on_update(&mut self, _bullet: &mut BulletData, _ctx: &mut BulletCtx) -> ModuleAction {
      ModuleAction::Keep
    }
    fn on_hit(&mut self, _bullet: &mut BulletData, _damage: f32) {}
    fn touch(&mut self, _bullet: &mut BulletData, _by: Toucher, _fx: &mut Effects) -> Contact {
      Contact::Hit
    }
  }

  impl<T: EntityModule> BulletModule for T {
    fn on_update(&mut self, bullet: &mut BulletData, ctx: &mut BulletCtx) -> ModuleAction {
      self.on_update(&mut bullet.base, ctx.σ)
    }
    fn on_hit(&mut self, bullet: &mut BulletData, damage: f32) {
      self.on_hit(&mut bullet.base, damage);
    }
  }
}
