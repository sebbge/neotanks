use super::base;
use crate::types::geo::{Angle, Radians, Rect, Vec2};

mod data;
use data::TankStats;
pub use data::{Behavior, MAX_LEVEL, TankData, XP_PER_LEVEL};
mod model;
pub use model::{Evolution, TankFactory, TankModel, TankRenDef};

pub mod bullet;
pub mod cannon;

#[non_exhaustive]
pub struct Tank {
  pub(crate) data: TankData,
  behaviors: Vec<&'static dyn Behavior>,
  pub(crate) cannons: Vec<cannon::Cannon>,
}
impl Tank {
  pub(crate) fn update(&mut self, dt: f32, bounds: &Rect) {
    self.cooldown1 = (self.cooldown1 - dt).max(0.0);
    self.t_shoot = (self.t_shoot - dt).max(0.0);
    self.t_invulnerable = (self.t_invulnerable - dt).max(0.0);
    self.t_regen = (self.t_regen - dt).max(0.0);
    self.t_damage = (self.t_damage - dt).max(0.0);

    self.data.base.damage.stat_increase(self.stats.body_damage, 1.5);
    self.data.base.max_health.stat_increase(self.stats.max_health, 2.0);

    self.data.regen_speed.stat_increase(self.data.stats.health_regen, 2.0);

    if self.data.base.health < self.data.base.max_health.actual() && self.data.t_regen <= 0.0 {
      self.data.base.health =
        (self.data.base.health + self.data.regen_speed.actual() * dt).min(self.data.base.max_health.actual());
    }

    self.behaviors.retain(|b| b.on_update(&mut self.data, dt).keep());

    self.data.base.pos = bounds.clamp_circle(self.data.base.pos, self.data.base.bbox.radius + 1.0);
    self.data.base.angle = self.data.i_angle;

    for c in &mut self.cannons {
      c.update(dt);
    }
  }

  pub(crate) fn shoot(&mut self) -> Vec<bullet::Bullet> {
    if !self.data.i_shooting {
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
      bullets.extend(c.try_fire(&mut self.data));
    }

    if !bullets.is_empty() {
      self.shot_mask |= mask;
    }

    bullets
  }

  pub(crate) fn input(&mut self, new_pos: Vec2, target_angle: Angle<Radians>, shooting: bool) {
    self.i_dir = new_pos.normalized();
    self.i_angle = target_angle;
    self.i_shooting = shooting;
  }

  pub(crate) fn take_damage(&mut self, damage: base::Increaseable<f32>) -> base::behavior::WasKilled {
    for b in &mut self.behaviors {
      let was_killed = b.on_damage(&mut self.data, damage.actual());
      if was_killed {
        return was_killed;
      }
    }
    false
  }

  pub(crate) fn can_damage(&self) -> bool {
    let data = &self.data;
    self.behaviors.iter().any(|b| b.can_body_damage(data))
  }

  pub fn xp(&mut self, amount: crate::types::Xp) {
    self.data.add_xp(amount);
    for b in &self.behaviors {
      b.on_gain_xp(&mut self.data, amount);
    }
  }

  #[inline]
  pub fn cannons(&self) -> &[cannon::Cannon] {
    &self.cannons
  }
}
impl Tank {
  pub fn add_behavior(&mut self, b: &'static dyn Behavior) {
    self.behaviors.push(b);
  }
}
