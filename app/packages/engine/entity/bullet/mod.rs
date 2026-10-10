use super::Entity;
use crate::types::{Incr, Vec2};

use module::BulletModule;
#[non_exhaustive]
pub struct Bullet {
  pub(crate) data: BulletData,
  modules: Vec<Box<dyn BulletModule>>,
}
impl Bullet {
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
  pub dir: Vec2,
  pub spread: f32,

  pub age: f32,
  pub(crate) max_age: f32,
}

//=
mod traits {
  use crate::entity::*;
  use crate::types::MouseInput;
  use crate::world::sim::Step;

  impl Updatable for Bullet {
    type Ctx = MouseInput;
    fn update(&mut self, σ: &Step, i: &Self::Ctx) {
      self.data.age += σ.dt;

      self.modules.retain_mut(|m| m.on_update(&mut self.data, σ, i).keep());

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
  use super::BulletData;
  use crate::entity::{EntityModule, ModuleAction};
  use crate::types::MouseInput;
  use crate::world::sim::Step;

  pub trait BulletModule: Send + Sync {
    fn on_create(&mut self, _bullet: &mut BulletData) {}
    fn on_update(&mut self, _bullet: &mut BulletData, _σ: &Step, _i: &MouseInput) -> ModuleAction {
      ModuleAction::Keep
    }
    fn on_hit(&mut self, _bullet: &mut BulletData, _damage: f32) {}
  }

  impl<T: EntityModule> BulletModule for T {
    fn on_update(&mut self, bullet: &mut BulletData, σ: &Step, _i: &MouseInput) -> ModuleAction {
      self.on_update(&mut bullet.base, σ)
    }
    fn on_hit(&mut self, bullet: &mut BulletData, damage: f32) {
      self.on_hit(&mut bullet.base, damage);
    }
  }
}
