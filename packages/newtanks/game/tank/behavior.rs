#![allow(unused)]
use engine::entity::{
  EntityBase, stat_scale,
  tank::{Behavior, BehaviorAction, MAX_LEVEL, TankData, TankFov, WasKilled},
};

pub struct BasicDamage;
impl Behavior for BasicDamage {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, data: &mut TankData, damage: f32) -> WasKilled {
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

// movement

const BASE_TANK_SPEED: f32 = 224.0;

pub struct BasicMovement(pub bool);
impl Behavior for BasicMovement {
  fn on_update(&self, data: &mut TankData, dt: f32) -> BehaviorAction {
    let speed = stat_scale(BASE_TANK_SPEED, data.stats.movement_speed, 1.0);
    let acceleration = stat_scale(600.0, data.stats.movement_speed, 1.0);
    let friction = 2.0;

    // input acceleration
    data.base.vel += data.input * acceleration * dt;

    // friction
    data.base.vel *= 1.0 / (1.0 + friction * dt);

    // max speed
    let vel_len = data.base.vel.length_squared().sqrt();
    if vel_len > speed {
      data.base.vel = data.base.vel / vel_len * speed;
    }

    // move
    data.base.pos += data.base.vel * dt;

    if self.0 {
      data.base.bbox.radius = data.base_radius + (data.level as f32 - 1.0) * 0.5;

      let progress = (data.level as f32 - 1.0) / (MAX_LEVEL as f32 - 1.0);

      let target_reduction = TankFov::Far.multiplier();

      let target_fov = data.base_fov * target_reduction;

      data.fov = data.base_fov + ((target_fov - data.base_fov) * progress);
    }
    BehaviorAction::Keep
  }
}

// invincible

pub struct Invincible;
impl Behavior for Invincible {
  fn on_update(&self, _data: &mut TankData, _dt: f32) -> BehaviorAction {
    BehaviorAction::Keep
  }

  fn on_damage(&self, _data: &mut TankData, _damage: f32) -> WasKilled {
    false
  }

  fn can_body_damage(&self, data: &TankData) -> bool {
    false
  }
}
