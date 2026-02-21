use super::Entity;
use crate::types::{Angle, Radians};

use module::ShapeModule;
#[non_exhaustive]
pub struct Shape {
  pub data: ShapeData,
  modules: Vec<Box<dyn ShapeModule>>,
}
impl Shape {
  pub const DEATH_TIMER: f32 = 0.25;

  pub fn add_module(&mut self, m: fn() -> Box<dyn ShapeModule>) {
    self.modules.push(m());
  }
}

#[non_exhaustive]
pub struct ShapeData {
  pub base: Entity,
  pub name: String,

  pub xp: u32,
  pub spin_speed: f32,             // rad/s
  pub angle: Angle<Radians>,       // visual rotation
  pub drift_angle: Angle<Radians>, // wander dir

  pub(crate) t_death: f32,
}

//=
mod traits {
  use crate::entity::*;
  use crate::types::Rect;

  impl Updatable for Shape {
    type Ctx = Rect;
    fn update(&mut self, dt: f32, bounds: &Self::Ctx) {
      self.modules.retain_mut(|m| m.on_update(&mut self.data, dt, bounds).keep());

      const SHAPE_FRICTION: f32 = 2.75;
      self.base.vel.scale(1.0 / (1.0 + SHAPE_FRICTION * dt));

      self.base.pos = bounds.clamp_circle(self.base.pos, self.base.bbox.radius);

      if self.is_dead() {
        self.t_death -= dt;
      }
    }
  }

  impl Physics for Shape {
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

  impl CollideWith<Shape> for Shape {
    const PAIR_DMG_FACTOR: f32 = 0.0;
  }
}

//
pub mod factory;
pub mod module {
  use super::ShapeData;
  use crate::entity::{EntityModule, ModuleAction};
  use crate::types::Rect;

  pub trait ShapeModule: Send + Sync {
    fn on_update(&mut self, _shape: &mut ShapeData, _dt: f32, _bounds: &Rect) -> ModuleAction {
      ModuleAction::Keep
    }
    fn on_hit(&mut self, _shape: &mut ShapeData, _damage: f32) {}
  }

  impl<T: EntityModule> ShapeModule for T {
    fn on_update(&mut self, shape: &mut ShapeData, dt: f32, _bounds: &Rect) -> ModuleAction {
      (*self).on_update(&mut shape.base, dt)
    }
    fn on_hit(&mut self, shape: &mut ShapeData, damage: f32) {
      (*self).on_hit(&mut shape.base, damage);
    }
  }
}
