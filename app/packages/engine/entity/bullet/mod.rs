use super::Entity;
use crate::types::Incr;

use module::BulletModule;
#[non_exhaustive]
pub struct Bullet {
  pub(crate) data: BulletData,
  modules: Vec<Box<dyn BulletModule>>,
}
impl Bullet {
  pub const MAX_AGE: f32 = 3.0;
  //  pub const HIT_TIMER: f32 = 0.075;
  pub const DEATH_TIMER: f32 = 0.05;

  pub fn add_module(&mut self, m: fn() -> Box<dyn BulletModule>) {
    self.modules.push(m());
  }
}

#[non_exhaustive]
pub struct BulletData {
  pub base: Entity,
  pub owner_id: u32,
  pub weak: bool,
  pub speed: Incr<f32>,
  pub spread: f32,

  pub age: f32,
  pub(crate) max_age: f32,

  pub(crate) t_death: f32,
}

//=
mod traits {
  use crate::entity::*;
  use crate::types::{MouseInput, Rect};

  impl Updatable for Bullet {
    type Ctx = (MouseInput, Rect);
    fn update(&mut self, dt: f32, (i, bounds): &Self::Ctx) {
      self.data.age += dt;

      self.modules.retain_mut(|m| m.on_update(&mut self.data, dt, i, bounds).keep());

      if self.is_dead() {
        self.data.t_death -= dt;
      }

      if self.data.age >= self.data.max_age || !bounds.contains(self.data.pos) {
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
  use super::BulletData;
  use crate::entity::{EntityModule, ModuleAction};
  use crate::types::{MouseInput, Rect};

  pub trait BulletModule: Send + Sync {
    fn on_create(&mut self, _bullet: &mut BulletData) {}
    fn on_update(&mut self, _bullet: &mut BulletData, _dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
      ModuleAction::Keep
    }
    fn on_hit(&mut self, _bullet: &mut BulletData, _damage: f32) {}
  }

  impl<T: EntityModule> BulletModule for T {
    fn on_update(&mut self, bullet: &mut BulletData, dt: f32, _i: &MouseInput, _bounds: &Rect) -> ModuleAction {
      self.on_update(&mut bullet.base, dt)
    }
    fn on_hit(&mut self, bullet: &mut BulletData, damage: f32) {
      self.on_hit(&mut bullet.base, damage);
    }
  }
}
