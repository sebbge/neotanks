use super::base;
use crate::types::{Rect, Vec2};

mod data;
pub use data::{Behavior, TankData};
use data::{MAX_LEVEL, TankStats, XP_PER_LEVEL};
mod model;
pub use model::{TankFactory, TankModel, TankRenDef};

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
    self.shoot_cooldown = (self.shoot_cooldown - dt).max(0.0);
    self.invulnerable_timer = (self.invulnerable_timer - dt).max(0.0);
    self.regen_delay = (self.regen_delay - dt).max(0.0);
    self.body_damage_cooldown = (self.body_damage_cooldown - dt).max(0.0);

    self.data.base.damage.stat_increase(self.stats.body_damage, 1.5);
    self.data.base.max_health.stat_increase(self.stats.max_health, 2.0);
    let mut health_regen = base::Increaseable::new(2.0); // 2.0: base health regen factor
    health_regen.stat_increase(self.data.stats.health_regen, 2.0);
    if self.data.base.health < self.data.base.max_health.actual() && self.data.regen_delay <= 0.0 {
      self.data.base.health =
        (self.data.base.health + health_regen.actual() * dt).min(self.data.base.max_health.actual());
    }

    self.behaviors.retain(|b| b.on_update(&mut self.data, dt).keep());

    self.data.base.pos = bounds.clamp_circle(self.data.base.pos, self.data.base.bbox.radius);
    self.data.base.angle = self.data.target_angle;

    for c in &mut self.cannons {
      c.update(dt);
    }
  }

  pub(crate) fn shoot(&mut self) -> Vec<bullet::Bullet> {
    if !self.data.shooting {
      return vec![];
    }
    let mut out = Vec::new();

    for c in &mut self.cannons {
      let bullets = c.try_fire(&mut self.data);
      out.extend(bullets);
    }
    out
  }

  pub(crate) fn input(&mut self, new_pos: Vec2, target_angle: f32, shooting: bool) {
    self.input = new_pos.normalized();
    self.target_angle = target_angle;
    self.shooting = shooting;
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
