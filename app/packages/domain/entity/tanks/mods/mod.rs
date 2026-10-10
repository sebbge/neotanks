use engine::meta::tank_module::*;
// =========================== //

mod stats;
pub use stats::*;
mod bot;
pub use bot::*;
// =========================== //

pub struct BasicMovement(pub bool);
impl TankModule for BasicMovement {
  fn on_update(&mut self, tank: &mut TankData, σ: &Step, _: &Perception) -> ModuleAction {
    const TANK_FRICTION: f32 = 0.9;

    tank.base.vel.offset(tank.i_dir * σ.per_s(tank.acceleration.actual()));
    tank.base.vel_apply(σ);
    tank.base.vel.scale(σ.decay(TANK_FRICTION));

    if self.0 {
      tank.base.bbox.radius = tank.base_radius + (tank.level as f32 - 1.0) * 0.4;

      tank.fov.set(tank.fov.base() / 1.01_f32.powf((tank.level as f32 - 1.0) / 2.0));
    }
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct Upgradable;
impl TankModule for Upgradable {
  fn on_update(&mut self, _base: &mut TankData, _state: &Step, _: &Perception) -> ModuleAction {
    ModuleAction::Keep
  }

  fn on_gain_xp(&self, data: &mut TankData, _xp: u32) {
    while data.level < engine::entity::tank::MAX_LEVEL
      && data.xp >= engine::entity::tank::XP_PER_LEVEL[data.level as usize]
    {
      data.level += 1;
      data.stat_points += 1;
    }
  }
}

pub struct Recoil(pub f32);
impl TankModule for Recoil {
  fn pre_shoot(&self, tank: &mut TankData, bullet: &mut BulletData) {
    if tank.base.absorb > 0.0 {
      let recoil = bullet.base.push * tank.base.absorb * self.0;
      tank.base.vel.offset(-bullet.dir * recoil);
    }
  }
}
