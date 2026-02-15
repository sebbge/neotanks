use engine::entity::tank::module::*;

use crate::tanks::TankFov;

const MAX_LEVEL: u8 = 50; //TODO: gamerules

use engine::entity::tank::factory::mod_;
const DEFAULT: ModuleSet = &[mod_!(BasicMovement(true))];

pub struct BasicMovement(pub bool);
impl TankModule for BasicMovement {
  fn on_update(&mut self, data: &mut TankData, dt: f32) -> ModuleAction {
    data.max_speed.stat_increase(data.stats.movement_speed, 1.0);
    // TODO: acceleration upgradable
    // data.acceleration.stat_increase(data.stats.movement_speed, 1.0);

    let friction = 2.0; // 2.0: base tank friction

    data.base.vel += data.i_dir * data.acceleration.actual() * dt;
    data.base.vel *= 1.0 / (1.0 + friction * dt);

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
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct Upgradable;
impl TankModule for Upgradable {
  fn on_update(&mut self, _base: &mut TankData, _dt: f32) -> ModuleAction {
    ModuleAction::Keep
  }

  fn on_gain_xp(&self, data: &mut TankData, _xp: engine::types::Xp) {
    while data.level < engine::entity::tank::MAX_LEVEL
      && data.xp >= engine::entity::tank::XP_PER_LEVEL[data.level as usize]
    {
      data.level += 1;
      data.stat_points += 1;
    }
  }
}
