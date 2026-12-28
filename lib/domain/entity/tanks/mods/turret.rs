use super::ballistics::Ballistics;
use engine::meta::tank_module::*;

pub struct TurretAI {
  range: f32,
}
impl TurretAI {
  const IDLE_SPIN: f32 = 0.01;
  const IDLE_REACH: f32 = 300.0;

  pub const fn new(range: f32) -> Self {
    Self { range }
  }

  fn target<'a>(&self, tank: &TankData, σ: &Step, world: &'a Perception) -> Option<&'a SeenTank> {
    let sight = Rect::squarec(tank.pos, self.range * 2.0);
    let range2 = self.range * self.range;
    let post = |t: &SeenTank| σ.bases.iter().any(|b| b.holder == Some(t.id));
    world
      .tanks_in(sight)
      .filter(|t| t.id != tank.id && !post(t) && !t.invulnerable && !t.team.allied(tank.team))
      .map(|t| (t, t.pos.distance_squared(tank.pos)))
      .filter(|&(_, d2)| d2 <= range2)
      .min_by(|a, b| a.1.total_cmp(&b.1))
      .map(|(t, _)| t)
  }
}
impl TankModule for TurretAI {
  fn on_update(&mut self, tank: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    match self.target(tank, σ, ctx.world) {
      Some(t) => {
        let (aim, _) = Ballistics::of(tank, σ.dt).lead(tank.pos, t.pos, t.vel);
        tank.set_input(Vec2::ZERO, aim - tank.pos, true, false);
      }
      None => {
        let angle = Angle::radians(*tank.i_angle + σ.per_s(Self::IDLE_SPIN));
        tank.set_input(Vec2::ZERO, Vec2::from_angle_scaled(angle, Self::IDLE_REACH), false, false);
      }
    }
    ModuleAction::Keep
  }
}

pub struct AutoTurrets {
  range: f32,
}
impl AutoTurrets {
  pub const fn new(range: f32) -> Self {
    Self { range }
  }

  fn target(&self, tank: &TankData, world: &Perception, from: Vec2) -> Option<(Vec2, Vec2)> {
    let sight = Rect::squarec(from, self.range * 2.0);
    let tanks = world
      .tanks_in(sight)
      .filter(|t| t.id != tank.id && !t.invulnerable && !t.team.allied(tank.team))
      .map(|t| (t.pos, t.vel));
    let shapes = world.shapes_in(sight).map(|s| (s.pos, s.vel));
    let range2 = self.range * self.range;
    tanks
      .chain(shapes)
      .map(|(pos, vel)| (pos, vel, pos.distance_squared(from)))
      .filter(|&(.., d2)| d2 <= range2)
      .min_by(|a, b| a.2.total_cmp(&b.2))
      .map(|(pos, vel, _)| (pos, vel))
  }
}
impl TankModule for AutoTurrets {
  fn on_update(&mut self, tank: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    for i in 0..tank.turrets.len() {
      let turret = &tank.turrets[i];
      let from = turret.pos(tank);
      match self.target(tank, ctx.world, from) {
        Some((pos, vel)) => {
          let (aim, reachable) = Ballistics::new(&turret.shot, turret.muzzle(tank), σ.dt).lead(from, pos, vel);
          let turret = &mut tank.turrets[i];
          let delta = aim - from;
          if delta.length_squared() > 0.0 {
            turret.angle = Angle::radians(delta.angle());
          }
          turret.trigger = reachable;
        }
        None => {
          let turret = &mut tank.turrets[i];
          turret.angle = Angle::radians(Angle::wrap(*turret.angle + σ.per_s(TurretAI::IDLE_SPIN)));
          turret.trigger = false;
        }
      }
    }
    ModuleAction::Keep
  }
}
