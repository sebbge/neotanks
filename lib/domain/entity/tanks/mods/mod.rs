use engine::meta::tank_module::*;
// =========================== //

mod ballistics;
mod stats;
pub use stats::*;
mod turret;
pub use turret::*;
mod hunter;
pub use hunter::*;
mod bot;
pub use bot::*;
// =========================== //

pub struct BasicMovement(pub bool);
impl BasicMovement {
  const FRICTION: f32 = 0.9;
  const FOV_PER_LEVEL: f32 = 1.01;
}
impl TankModule for BasicMovement {
  fn on_update(&mut self, tank: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    tank.base.vel.offset(tank.i_dir * σ.per_s(tank.acceleration.actual()));
    tank.base.vel_apply(σ);
    tank.base.vel.scale(σ.decay(Self::FRICTION));

    if self.0 {
      tank.base.bbox.radius = tank.base_radius * σ.rules.growth(tank.level);

      tank.fov.set(tank.fov.base() / Self::FOV_PER_LEVEL.powf((tank.level as f32 - 1.0) / 2.0));
    }
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct AutoFire;
impl TankModule for AutoFire {
  fn on_update(&mut self, tank: &mut TankData, _ctx: &mut Ctx) -> ModuleAction {
    tank.i_auto = true;
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct Dominator;
impl TankModule for Dominator {
  fn on_dead(&mut self, tank: &TankData, killer: Option<Team>) -> Outcome {
    Outcome::SetTeam(if tank.team.is_none() { killer } else { None })
  }
}

#[derive(Default)]
pub struct PushShapes;
impl TankModule for PushShapes {
  fn touch(&mut self, _tank: &TankData, _shape: &ShapeData, _fx: &mut Effects) -> Contact {
    Contact::Push
  }
}

pub struct Convert {
  pub into: &'static Claim,
  pub odds: &'static [(&'static str, f32)],
  pub default: f32,
}
impl Convert {
  fn fate(serial: u32) -> f32 {
    let mixed = serial.wrapping_mul(0x9E37_79B9) ^ (serial >> 16);
    (mixed.wrapping_mul(0x85EB_CA6B) >> 8) as f32 / (1 << 24) as f32
  }
}
impl TankModule for Convert {
  fn touch(&mut self, tank: &TankData, shape: &ShapeData, fx: &mut Effects) -> Contact {
    let odds = self.odds.iter().find(|(name, _)| *name == shape.name).map_or(self.default, |&(_, odds)| odds);
    if tank.claimed >= self.into.max || Self::fate(shape.serial) >= odds {
      return Contact::Hit;
    }
    fx.convert(tank.id, shape.id, self.into);
    Contact::Push
  }
}

pub struct Recoil(pub f32);
impl TankModule for Recoil {
  fn pre_shoot(&mut self, tank: &mut TankData, bullet: &mut BulletData) {
    if tank.base.absorb > 0.0 {
      let recoil = bullet.kickback * tank.base.absorb * self.0;
      tank.base.vel.offset(-bullet.dir * recoil);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::Convert;

  #[test]
  fn fate_is_uniform_enough() {
    let rolls: Vec<f32> = (1..=20_000).map(Convert::fate).collect();
    assert!(rolls.iter().all(|r| (0.0..1.0).contains(r)));
    let quarter = rolls.iter().filter(|&&r| r < 0.25).count() as f32 / rolls.len() as f32;
    assert!((quarter - 0.25).abs() < 0.02, "{quarter}");
  }
}
