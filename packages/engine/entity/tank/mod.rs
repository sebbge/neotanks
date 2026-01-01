use super::base;
use crate::types::{Rect, Vec2, Xp};

mod data;
pub use data::{Behavior, CloneBehavior, TankData};
use data::{MAX_LEVEL, TankStats, XP_PER_LEVEL};
mod model;
pub use model::{TankFactory, TankModel};

pub mod bullet;
pub mod cannon;

#[non_exhaustive]
pub struct Tank {
  pub(crate) data: TankData,
  behaviors: Vec<Box<dyn Behavior>>,
  cannons: Vec<cannon::Cannon>,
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

  pub(crate) fn xp(&mut self, xp: Xp) {
    self.xp += xp;

    // level up
    while self.level < MAX_LEVEL && self.xp >= XP_PER_LEVEL[self.level as usize] {
      self.level += 1;
      self.stat_points += 1;
    }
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

  pub(crate) fn apply_damage_cooldown(&mut self) {
    self.data.body_damage_cooldown = 0.1;
  }

  pub(crate) fn upgrade_stat(&mut self, stat_index: u8) -> bool {
    if self.data.stat_points == 0 {
      return false;
    }

    let stat = match stat_index {
      0 => &mut self.data.stats.health_regen,
      1 => &mut self.data.stats.max_health,
      2 => &mut self.data.stats.body_damage,
      3 => &mut self.data.stats.bullet_speed,
      4 => &mut self.data.stats.bullet_penetration,
      5 => &mut self.data.stats.bullet_damage,
      6 => &mut self.data.stats.reload,
      7 => &mut self.data.stats.movement_speed,
      _ => return false,
    };

    if *stat >= 7 {
      return false;
    }

    *stat += 1;
    self.data.stat_points -= 1;
    true
  }
}
impl Tank {
  pub fn add_behavior(&mut self, b: impl Behavior) {
    self.behaviors.push(Box::new(b));
  }

  pub fn cannons(&self) -> &[cannon::Cannon] {
    &self.cannons
  }
}
