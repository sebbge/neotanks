use engine::meta::tank_module::*;
// =========================== //

mod stats;
pub use stats::*;
// =========================== //

pub struct BasicMovement(pub bool);
impl TankModule for BasicMovement {
  fn on_update(&mut self, tank: &mut TankData, dt: f32) -> ModuleAction {
    const TANK_FRICTION: f32 = 25.0 / 9.0;
    const REF_TPS: f32 = 25.0;

    tank.base.vel_apply(dt);
    tank.base.vel.scale(1.0 / (1.0 + TANK_FRICTION * dt));
    tank.base.vel.offset(tank.i_dir * tank.acceleration.actual() * dt * REF_TPS);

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
  fn on_update(&mut self, _base: &mut TankData, _dt: f32) -> ModuleAction {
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
