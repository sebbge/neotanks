pub mod cannon;
use super::{Bullet, Entity};
use crate::types::{Angle, Incr, MouseInput, Radians, Vec2};

use module::TankModule;
#[non_exhaustive]
pub struct Tank {
  pub(crate) data: TankData,
  modules: Vec<Box<dyn TankModule>>,
  pub(crate) cannons: Vec<cannon::Cannon>,
}
impl Tank {
  pub(crate) fn shoot(&mut self, ids: &crate::Ids) -> Vec<Bullet> {
    if !self.data.i_mouse.left {
      return Vec::new();
    }

    self.data.cadence.stat_reduce(self.stats.reload, 1.5);
    let cadence = self.cadence.actual();
    if cadence <= 0.0 {
      return Vec::new();
    }

    if self.cooldown1 <= 0.0 {
      self.cooldown1 = cadence;
      self.shot_mask = 0;
    }

    let secondary = self.cooldown1 <= cadence / 2.0;
    let mask = if secondary { 0b10 } else { 0b01 };

    if (self.shot_mask & mask) != 0 {
      return Vec::new();
    }

    let mut bullets = Vec::new();
    for c in self.cannons.iter_mut().filter(|c| c.barrel.secondary == secondary) {
      bullets.extend(c.try_fire(&mut self.data, ids));
    }

    if !bullets.is_empty() {
      self.shot_mask |= mask;
    }

    bullets
  }

  pub(crate) fn input(&mut self, new_dir: Vec2, t_angle: Angle<Radians>, mouse: crate::types::MouseInput) {
    self.i_dir = new_dir.normalized();
    self.i_angle = t_angle;
    self.i_mouse = mouse;
  }

  pub fn xp(&mut self, amount: u32) {
    self.xp += amount;
    for b in &self.modules {
      b.on_gain_xp(&mut self.data, amount);
    }
  }

  #[inline]
  pub fn cannons(&self) -> &[cannon::Cannon] {
    &self.cannons
  }

  //TODO: module-based stat model
  pub(crate) fn upgrade_stat(&mut self, stat_index: u8) -> bool {
    if self.stat_points == 0 {
      return false;
    }

    let stat = match stat_index {
      // 0 => &mut self.stats.health_regen,
      1 => &mut self.stats.max_health,
      2 => &mut self.stats.body_damage,
      3 => &mut self.stats.bullet_speed,
      4 => &mut self.stats.bullet_penetration,
      5 => &mut self.stats.bullet_damage,
      6 => &mut self.stats.reload,
      7 => &mut self.stats.movement_speed,
      _ => return false,
    };

    if *stat >= 7 {
      return false;
    }

    *stat += 1;
    self.stat_points -= 1;
    true
  }
}
impl Tank {
  pub fn add_module(&mut self, m: fn() -> Box<dyn TankModule>) {
    self.modules.push(m());
  }
}

#[non_exhaustive]
pub struct TankData {
  pub base: Entity,
  pub name: String,
  pub mid: u16,

  pub base_radius: f32,
  pub fov: Incr<f32>,

  pub max_speed: Incr<f32>,
  pub acceleration: Incr<f32>,
  pub regen_speed: Incr<f32>,

  pub xp: u32,
  pub level: u8,
  pub stat_points: u8,
  pub stats: TankStats,
  pub kills: u32,

  // cannons
  pub cadence: Incr<f32>, // reload time (s)
  pub cooldown1: f32,     // (s) time remaining in current firing cycle
  pub shot_mask: u8,      // bit0: primary half fired, bit1: secondary half fired

  // user input
  pub i_dir: Vec2,
  pub i_angle: Angle<Radians>,
  pub i_mouse: MouseInput,

  // timers
  pub t_shoot: f32,
  pub t_invulnerable: f32,
}

// =
mod traits {
  use crate::entity::*;
  use crate::types::Rect;

  impl Updatable for Tank {
    type Ctx = Rect;
    fn update(&mut self, dt: f32, bounds: &Self::Ctx) {
      self.cooldown1 = (self.cooldown1 - dt).max(0.0);
      self.t_shoot = (self.t_shoot - dt).max(0.0);
      self.t_invulnerable = (self.t_invulnerable - dt).max(0.0);

      self.data.base.damage.stat_increase(self.stats.body_damage, 2.0);
      self.data.base.max_health.stat_increase(self.stats.max_health, 4.0);

      self.modules.retain_mut(|m| m.on_update(&mut self.data, dt).keep());

      self.pos = bounds.clamp_circle(self.pos, self.bbox.radius + 1.0);

      for c in &mut self.cannons {
        c.update(dt);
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
pub mod factory;
pub mod module {
  use super::TankData;
  use crate::entity::{EntityModule, ModuleAction};

  pub type ModuleSet = &'static [fn() -> Box<dyn TankModule>];

  pub trait TankModule: Send + Sync {
    fn on_update(&mut self, _base: &mut TankData, _dt: f32) -> ModuleAction {
      ModuleAction::Keep
    }
    fn on_hit(&mut self, _base: &mut TankData, _damage: f32) {}
    fn on_gain_xp(&self, _base: &mut TankData, _xp: u32) {}
  }

  impl<T: EntityModule> TankModule for T {
    fn on_update(&mut self, base: &mut TankData, dt: f32) -> ModuleAction {
      self.on_update(&mut base.base, dt)
    }
    fn on_hit(&mut self, base: &mut TankData, damage: f32) {
      self.on_hit(&mut base.base, damage);
    }
  }
}

//
// TODO: gamerules
pub const MAX_LEVEL: u8 = 50;
pub const XP_PER_LEVEL: [u32; MAX_LEVEL as usize] = [
  0, 30, 91, 174, 276, 394, 527, 675, 836, 1009, 1194, 1391, 1599, 1817, 2046, 2285, 2533, 2792, 3059, 3335, 3621,
  3914, 4217, 4528, 4847, 5174, 5509, 5852, 6203, 6561, 6927, 7300, 7680, 8068, 8462, 8864, 9273, 9688, 10111, 10540,
  10975, 11418, 11866, 12322, 12783, 13251, 13726, 14206, 14693, 15186,
];

//TODO: module-based stat model
#[derive(Default, Clone, Copy)]
pub struct TankStats {
  // pub health_regen: u8,
  pub max_health: u8,
  pub body_damage: u8,
  pub bullet_speed: u8,
  pub bullet_penetration: u8,
  pub bullet_damage: u8,
  pub reload: u8,
  pub movement_speed: u8,
}
