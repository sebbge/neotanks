use super::*;
// ============================ //

/// ![Sentry](https://localhost:5174/tank/Sentry.png)
pub struct Sentry;
impl Sentry {
  const fn launcher(angle: f32) -> CannonModel {
    CannonModel { angle_offset: Angle::new(angle), bullet: &HTrapper::TRAP, ..Trapper::CANNON }
  }
}
impl TankFactory for Sentry {
  const MODEL: TankModel = TankModel {
    mid: 40,
    class: TankClass::D,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER.with(role::SUPPORT)),
    cadence: 0.9,
    modules: standard_mods!(true, mod_!(AutoTurrets::new(Standard::AUTO_SIGHT))),
    cannons: &[Self::launcher(0.0), Self::launcher(90.0), Self::launcher(180.0), Self::launcher(-90.0)],
    turrets: &[Standard::AUTO_TURRET],
    ..Standard::TANK
  };
}

/// ![HSentry](https://localhost:5174/tank/HSentry.png)
pub struct HSentry;
impl HSentry {
  pub(super) const RELOAD: f32 = 4.0;

  pub(super) const LAUNCHER: CannonModel = CannonModel {
    bullet: &BulletModel {
      modules: &[mod_!(Trap(0.7)), mod_!(BasicDamage), mod_!(Mend::new(HTrapper::HEAL))],
      ..HTrapper::HEAL_TRAP
    },
    ..HTrapper::HEAL_LAUNCHER
  };

  const fn launcher(angle: f32) -> CannonModel {
    CannonModel { angle_offset: Angle::new(angle), ..Self::LAUNCHER }
  }
}
impl TankFactory for HSentry {
  const MODEL: TankModel = TankModel {
    mid: 42,
    cadence: Self::RELOAD,
    cannons: &[Self::launcher(0.0), Self::launcher(90.0), Self::launcher(180.0), Self::launcher(-90.0)],
    ..Sentry::MODEL
  };
}
