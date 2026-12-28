use super::ballistics::Ballistics;
use engine::meta::tank_module::*;

#[derive(Default)]
pub struct Hunter;
impl TankModule for Hunter {
  fn on_update(&mut self, tank: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    let near = |t: &&SeenTank| t.pos.distance_squared(tank.pos);
    let prey = ctx.world.tanks_in(*σ.bounds).filter(|t| t.ranked).min_by(|a, b| near(a).total_cmp(&near(b)));
    match prey {
      Some(t) => {
        let (aim, _) = Ballistics::of(tank, σ.dt).lead(tank.pos, t.pos, t.vel);
        let (dir, _) = tank.dir_dist_to(t.pos);
        tank.set_input(dir, aim - tank.pos, true, false);
      }
      None => tank.set_input(Vec2::ZERO, tank.i_aim, false, false),
    }
    ModuleAction::Keep
  }
}
