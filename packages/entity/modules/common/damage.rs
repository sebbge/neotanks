use engine::{
  entity::base::{
    Entity,
    module::{EntityModule, ModuleAction},
  },
  types::Incr,
};

#[derive(Default)]
pub struct BasicDamage;
impl EntityModule for BasicDamage {
  fn on_hit(&mut self, base: &mut Entity, damage: f32) {
    if !base.is_dead() {
      base.take_damage(damage);
    }
  }
}

#[derive(Default)]
pub struct HealthRegen {
  stat_regen: u8,
  regen_speed: Incr<f32>,
  t_regen: f32,
}
impl EntityModule for HealthRegen {
  fn on_update(&mut self, entity: &mut Entity, dt: f32) -> ModuleAction {
    self.t_regen = (self.t_regen - dt).max(0.0);

    self.regen_speed.stat_increase(self.stat_regen, 2.0);

    if entity.health < entity.max_health.actual() && self.t_regen <= 0.0 {
      entity.health = (entity.health + self.regen_speed.actual() * dt).min(entity.max_health.actual());
    }

    ModuleAction::Keep
  }

  fn on_hit(&mut self, base: &mut Entity, _d: f32) {
    if !base.is_dead() {
      self.t_regen = 5.0;
    }
  }
}

#[derive(Default)]
pub struct Invincible;
impl EntityModule for Invincible {
  fn on_hit(&mut self, _data: &mut Entity, _damage: f32) {}
}
