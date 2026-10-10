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

    let pellets: usize =
      self.cannons.iter().filter(|c| c.barrel.secondary == secondary).map(|c| c.barrel.pellets as usize).sum();

    if pellets == 0 {
      return Vec::new();
    }

    let mut bullets = Vec::with_capacity(pellets);
    {
      let mut ids_guard = ids.lock().unwrap();

      for c in &mut self.cannons {
        if c.barrel.secondary == secondary {
          c.fire_into(&mut self.data, &mut ids_guard, &mut bullets);
        }
      }
    }

    self.shot_mask |= mask;

    if !self.modules.is_empty() {
      for bullet in &mut bullets {
        for m in &self.modules {
          m.pre_shoot(&mut self.data, bullet);
        }
      }
    }

    bullets
  }

  pub(crate) fn input(&mut self, new_dir: Vec2, aim: Vec2, left: bool, right: bool) {
    self.i_dir = new_dir.normalized();
    if aim.length_squared() > 0.0 {
      let (x, y) = aim.split();
      self.i_angle = Angle::radians(y.atan2(x));
    }
    self.i_aim = aim;
    self.i_mouse.left = left;
    self.i_mouse.right = right;
    self.i_mouse.pos = self.pos + aim;
  }

  pub fn xp(&mut self, amount: u32) {
    self.xp += amount;
    for b in &self.modules {
      b.on_gain_xp(&mut self.data, amount);
    }
  }

  pub(crate) fn set_level(&mut self, level: u8) {
    let level = level.clamp(1, MAX_LEVEL);
    let spent: u32 = self.stats().iter().map(|&(_, value, _)| value as u32).sum();
    self.xp = XP_PER_LEVEL[level as usize - 1];
    self.level = level;
    self.stat_points = (level as u32 - 1).saturating_sub(spent) as u8;
  }

  #[inline]
  pub fn cannons(&self) -> &[cannon::Cannon] {
    &self.cannons
  }

  pub(crate) fn upgrade_stat(&mut self, stat_index: u8) -> bool {
    if self.stat_points == 0 {
      return false;
    }
    let upgraded = self.modules.iter_mut().any(|m| {
      if m.stat_id() == Some(stat_index) && m.stat_get() < m.stat_max() {
        m.stat_upgrade();
        true
      } else {
        false
      }
    });
    if upgraded {
      self.stat_points -= 1;
    }
    upgraded
  }

  pub fn stats(&self) -> Vec<(u8, u8, u8)> {
    self.modules.iter().filter_map(|m| Some((m.stat_id()?, m.stat_get()?, m.stat_max()?))).collect()
  }

  pub(crate) fn inherit_stats(&mut self, stats: &[(u8, u8, u8)]) {
    for m in &mut self.modules {
      let Some(id) = m.stat_id() else { continue };
      let Some(&(_, value, _)) = stats.iter().find(|(sid, _, _)| *sid == id) else { continue };
      for _ in 0..value {
        m.stat_upgrade();
      }
    }
  }
}
impl Tank {
  pub fn add_module(&mut self, m: fn() -> Box<dyn TankModule>) {
    self.modules.push(m());
  }

  pub fn prepend_module(&mut self, m: fn() -> Box<dyn TankModule>) {
    self.modules.insert(0, m());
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

  pub xp: u32,
  pub level: u8,
  pub stat_points: u8,
  pub kills: u32,

  // cannons
  pub cadence: Incr<f32>, // reload time (s)
  pub cooldown1: f32,     // (s) time remaining in current firing cycle
  pub shot_mask: u8,      // bit0: primary half fired, bit1: secondary half fired

  // user input
  pub i_dir: Vec2,
  pub i_angle: Angle<Radians>,
  pub i_aim: Vec2,
  pub i_mouse: MouseInput,

  // timers
  pub t_shoot: f32,
  pub t_invulnerable: f32,
}

// =
mod traits {
  use crate::entity::*;
  use crate::world::sim::{Perception, Step};

  impl Updatable for Tank {
    type Ctx = Perception;
    fn update(&mut self, σ: &Step, world: &Self::Ctx) {
      self.i_mouse.pos = self.pos + self.i_aim;
      self.cooldown1 = (self.cooldown1 - σ.dt).max(0.0);
      self.t_shoot = (self.t_shoot - σ.dt).max(0.0);
      self.t_invulnerable = (self.t_invulnerable - σ.dt).max(0.0);

      self.modules.retain_mut(|m| m.on_update(&mut self.data, σ, world).keep());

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
  use crate::entity::bullet::BulletData;
  use crate::entity::{EntityModule, ModuleAction};
  use crate::world::sim::{Perception, Step};

  pub type ModuleSet = &'static [fn() -> Box<dyn TankModule>];

  pub trait TankModule: Send + Sync {
    fn stat_id(&self) -> Option<u8> {
      None
    }
    fn stat_get(&self) -> Option<u8> {
      None
    }
    fn stat_max(&self) -> Option<u8> {
      None
    }
    fn stat_upgrade(&mut self) {}
    fn pre_shoot(&self, _tank: &mut TankData, _bullet: &mut BulletData) {}

    fn on_update(&mut self, _tank: &mut TankData, _σ: &Step, _world: &Perception) -> ModuleAction {
      ModuleAction::Keep
    }
    fn on_hit(&mut self, _tank: &mut TankData, _damage: f32) {}
    fn on_gain_xp(&self, _tank: &mut TankData, _xp: u32) {}
  }

  impl<T: EntityModule> TankModule for T {
    fn on_update(&mut self, base: &mut TankData, σ: &Step, _world: &Perception) -> ModuleAction {
      self.on_update(&mut base.base, σ)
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
