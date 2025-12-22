use super::{Behavior, BehaviorAction, MAX_LEVEL, TankData, TankFov};
use crate::game::world::stat_scale;

const BASE_TANK_SPEED: f32 = 224.0;

pub struct BasicMovement(pub bool);
impl Behavior for BasicMovement {
  fn on_update(&self, tank: &mut TankData, dt: f32) -> BehaviorAction {
    let speed = stat_scale(BASE_TANK_SPEED, tank.stats.movement_speed, 1.0);
    let acceleration = stat_scale(600.0, tank.stats.movement_speed, 1.0);
    let friction = 2.0;

    // input acceleration
    tank.vel += tank.input * acceleration * dt;

    // friction
    tank.vel *= 1.0 / (1.0 + friction * dt);

    // max speed
    let vel_len = tank.vel.length_squared().sqrt();
    if vel_len > speed {
      tank.vel = tank.vel / vel_len * speed;
    }

    // move
    tank.pos += tank.vel * dt;

    if self.0 {
      tank.radius = tank.base_radius + (tank.level as f32 - 1.0) * 0.5;

      let progress = (tank.level as f32 - 1.0) / (MAX_LEVEL as f32 - 1.0);

      let target_reduction = TankFov::Far.multiplier();

      let target_fov = tank.base_fov * target_reduction;

      tank.fov = tank.base_fov + ((target_fov - tank.base_fov) * progress);
    }
    BehaviorAction::Keep
  }
}
