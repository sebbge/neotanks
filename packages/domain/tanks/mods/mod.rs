use engine::meta::tank_module::*;
// =========================== //

const MAX_LEVEL: u8 = 50; //TODO: gamerules

pub struct BasicMovement(pub bool);
impl TankModule for BasicMovement {
  fn on_update(&mut self, tank: &mut TankData, dt: f32) -> ModuleAction {
    const TANK_FRICTION: f32 = 2.75;

    tank.acceleration.stat_increase(tank.stats.movement_speed, 0.87);

    tank.base.vel_apply(dt);
    tank.base.vel.scale(1.0 / (1.0 + TANK_FRICTION * dt));
    tank.base.vel.offset(tank.i_dir * tank.acceleration.actual() * dt);

    if self.0 {
      //TODO: hp increase +2 per level
      tank.base.bbox.radius = tank.base_radius + (tank.level as f32 - 1.0) * 0.2;

      let progress = (tank.level as f32 - 1.0) / (MAX_LEVEL as f32 - 1.0);

      let target_reduction = super::TankFov::Far.multiplier();

      let target_fov = tank.fov.base() * target_reduction * 1.5;
      tank.fov.set(tank.fov.base() + ((target_fov - tank.fov.base()) * progress));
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
