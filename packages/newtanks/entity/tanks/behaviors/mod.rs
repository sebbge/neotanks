use super::TankFov;
use engine::entity::{
  base::{Increaseable, behavior},
  tank::{Behavior, TankData},
};

const MAX_LEVEL: u8 = 50; //TODO: gamerules

pub mod bullet;

#[derive(Clone)]
pub struct BasicDamage;
impl Behavior for BasicDamage {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> behavior::BehaviorAction {
    behavior::BehaviorAction::Keep
  }

  fn on_damage(&self, data: &mut TankData, damage: f32) -> bool {
    if data.base.health <= 0.0 {
      return false;
    }

    if data.invulnerable_timer > 0.0 {
      return false;
    }

    data.base.health -= damage;
    data.base.health = data.base.health.max(0.0);
    data.regen_delay = 4.0;
    data.base.health <= 0.0
  }
}

#[derive(Clone)]
pub struct BasicMovement(pub bool);
impl Behavior for BasicMovement {
  fn on_update(&self, data: &mut TankData, dt: f32) -> behavior::BehaviorAction {
    let mut speed = Increaseable::new(224.0); // 224.0: base tank speed
    speed.stat_increase(data.stats.movement_speed, 1.0);

    let mut acc = Increaseable::new(600.0); // 600.0: base tank acceleration
    acc.stat_increase(data.stats.movement_speed, 1.0);

    let friction = 2.0; // 2.0: base tank friction

    data.base.vel += data.input * acc.actual() * dt;
    data.base.vel *= 1.0 / (1.0 + friction * dt);

    // max speed
    let vel_len = data.base.vel.length_squared().sqrt();
    if vel_len > speed.actual() {
      data.base.vel = data.base.vel / vel_len * speed.actual();
    }

    data.base.pos += data.base.vel * dt;

    if self.0 {
      data.base.bbox.radius = data.base_radius + (data.level as f32 - 1.0) * 0.5;

      let progress = (data.level as f32 - 1.0) / (MAX_LEVEL as f32 - 1.0);

      let target_reduction = TankFov::Far.multiplier();

      let target_fov = data.base_fov * target_reduction;

      data.fov = data.base_fov + ((target_fov - data.base_fov) * progress);
    }
    behavior::BehaviorAction::Keep
  }
}

// invincible

#[derive(Clone)]
pub struct Invincible;
impl Behavior for Invincible {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> behavior::BehaviorAction {
    behavior::BehaviorAction::Keep
  }

  fn on_damage(&self, _data: &mut TankData, _damage: f32) -> bool {
    false
  }

  fn can_body_damage(&self, _data: &TankData) -> bool {
    false
  }
}
