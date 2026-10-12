use super::*;
// ============================ //

/// ![OctoTank](https://localhost:5174/tank/OctoTank.png)
pub struct OctoTank;
impl OctoTank {
  const BULLET: BulletModel = BulletModel { damage: 0.65, ..Standard::BULLET };

  const fn cannon(angle: f32, secondary: bool) -> CannonModel {
    CannonModel { bullet: &Self::BULLET, secondary, ..Standard::aimed(angle) }
  }
}
impl TankFactory for OctoTank {
  const MODEL: TankModel = TankModel {
    mid: 5,
    class: TankClass::C,
    traits: TankTraits::PLAYABLE.tagged(role::FLANK.with(role::SPRAY)),
    cannons: &[
      Self::cannon(-45.0, true),
      Self::cannon(45.0, true),
      Self::cannon(-135.0, true),
      Self::cannon(135.0, true),
      Self::cannon(180.0, false),
      Self::cannon(-90.0, false),
      Self::cannon(90.0, false),
      Self::cannon(0.0, false),
    ],
    ..Standard::TANK
  };
}

/// ![HTrapper](https://localhost:5174/tank/HTrapper.png)
pub struct HTrapper;
impl HTrapper {
  pub(super) const HEAL: f32 = 30.0;

  pub(super) const TRAP: BulletModel = BulletModel { health: 2.4, damage: 1.2, ..Standard::TRAP };

  pub(super) const HEAL_TRAP: BulletModel = BulletModel {
    bbox: RPoly::polygon(1.2, 3).starred(),
    health: 0.5,
    damage: 0.0,
    lifetime: 10.0,
    paint: Some(Paint::Rgb(0x63D471)),
    modules: &[mod_!(Trap(Trap::FRICTION)), mod_!(BasicDamage), mod_!(Mend::new(Self::HEAL))],
    ..Standard::TRAP
  };

  pub(super) const HEAL_LAUNCHER: CannonModel = CannonModel {
    dist: Vec2::new(55.0, 0.0),
    bbox: IPoly::trapezoid(30.0, 28.0, 42.0),
    bullet: &Self::HEAL_TRAP,
    kickback: 0.5,
    ..Standard::CANNON
  };
}
impl TankFactory for HTrapper {
  const MODEL: TankModel = TankModel {
    mid: 32,
    class: TankClass::C,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER),
    cadence: 0.9,
    cannons: &[
      CannonModel { bullet: &Self::TRAP, ..Trapper::CANNON },
      CannonModel { angle_offset: Angle::new(180.0), secondary: true, period: 4, ..Self::HEAL_LAUNCHER },
    ],
    ..Standard::TANK
  };
}

/// ![MegaTrapper](https://localhost:5174/tank/MegaTrapper.png)
pub struct MegaTrapper;
impl MegaTrapper {
  const TRAP: BulletModel = BulletModel {
    bbox: RPoly::polygon(Standard::TRAP_SIZE * 1.6, 3).starred(),
    health: 3.2,
    damage: 1.6,
    ..Standard::TRAP
  };

  const CANNON: CannonModel = CannonModel {
    dist: Vec2::new(30.0, 0.0),
    bbox: IPoly::barrel(60.0, 54.6),
    parts: &[CannonPart { offset: Vec2::new(43.0, 0.0), bbox: IPoly::trapezoid(26.0, 54.6, 92.82) }],
    bullet: &Self::TRAP,
    kickback: 4.0,
    ..Standard::CANNON
  };
}
impl TankFactory for MegaTrapper {
  const MODEL: TankModel = TankModel {
    mid: 34,
    class: TankClass::C,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER),
    cadence: 1.98,
    cannons: &[Self::CANNON],
    ..Standard::TANK
  };
}

/// ![Booster](https://localhost:5174/tank/Booster.png)
pub struct Booster;
impl TankFactory for Booster {
  const MODEL: TankModel = TankModel {
    mid: 23,
    class: TankClass::C,
    cannons: &[
      CannonModel { kickback: 0.2, ..Standard::CANNON },
      CannonModel { dist: Vec2::new(33.0, 0.0), secondary: false, ..TriAngle::thruster(135.0) },
      CannonModel { dist: Vec2::new(33.0, 0.0), secondary: false, ..TriAngle::thruster(225.0) },
      TriAngle::thruster(150.0),
      TriAngle::thruster(210.0),
    ],
    ..TriAngle::MODEL
  };
}
