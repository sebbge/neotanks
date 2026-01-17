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

    if data.t_invulnerable > 0.0 {
      return false;
    }

    data.base.health -= damage;
    data.base.health = data.base.health.max(0.0);
    data.t_regen = 4.0;
    data.base.health <= 0.0
  }
}

#[derive(Clone)]
pub struct BasicMovement(pub bool);
impl Behavior for BasicMovement {
  fn on_update(&self, data: &mut TankData, dt: f32) -> behavior::BehaviorAction {
    data.max_speed.stat_increase(data.stats.movement_speed, 1.0);
    // TODO: acceleration upgradable
    // data.acceleration.stat_increase(data.stats.movement_speed, 1.0);

    let friction = 2.0; // 2.0: base tank friction

    data.base.vel += data.i_dir * data.acceleration.actual() * dt;

    data.base.vel *= 1.0 / (1.0 + friction * dt);

    // max speed
    let vel_len = data.base.vel.length_squared().sqrt();
    if vel_len > data.max_speed.actual() {
      data.base.vel = data.base.vel / vel_len * data.max_speed.actual();
    }

    data.base.pos += data.base.vel * dt;

    if self.0 {
      data.base.bbox.radius = data.base_radius + (data.level as f32 - 1.0) * 0.2;

      let progress = (data.level as f32 - 1.0) / (MAX_LEVEL as f32 - 1.0);

      let target_reduction = TankFov::Far.multiplier();

      let target_fov = data.fov.base() * target_reduction * 1.5;
      data.fov.set(data.fov.base() + ((target_fov - data.fov.base()) * progress));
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

#[derive(Clone)]
pub struct Upgradable;
impl Behavior for Upgradable {
  fn on_gain_xp(&self, data: &mut TankData, _xp: engine::types::Xp) {
    while data.level < engine::entity::tank::MAX_LEVEL
      && data.xp >= engine::entity::tank::XP_PER_LEVEL[data.level as usize]
    {
      data.level += 1;
      data.stat_points += 1;
    }
  }
}
