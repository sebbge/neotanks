use super::*;
// ============================ //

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

pub struct HTrapper;
impl HTrapper {
  const HEAL: f32 = 30.0;

  pub(super) const TRAP: BulletModel = BulletModel { health: 2.4, damage: 1.2, ..Standard::TRAP };

  const HEAL_TRAP: BulletModel = BulletModel {
    bbox: RPoly::polygon(1.2, 3).starred(),
    health: 0.5,
    damage: 0.0,
    lifetime: 10.0,
    paint: Some(Paint::Rgb(0x63D471)),
    modules: &[mod_!(Trap), mod_!(BasicDamage), mod_!(Mend::new(Self::HEAL))],
    ..Standard::TRAP
  };
}
impl TankFactory for HTrapper {
  const MODEL: TankModel = TankModel {
    mid: 32,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER),
    cadence: 0.9,
    cannons: &[
      CannonModel { bullet: &Self::TRAP, ..Trapper::CANNON },
      CannonModel {
        dist: Vec2::new(55.0, 0.0),
        bbox: IPoly::trapezoid(30.0, 28.0, 42.0),
        bullet: &Self::HEAL_TRAP,
        secondary: true,
        period: 4,
        kickback: 0.5,
        ..Standard::aimed(180.0)
      },
    ],
    ..Standard::TANK
  };
}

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
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER),
    cadence: 1.98,
    cannons: &[Self::CANNON],
    ..Standard::TANK
  };
}

pub struct MegaHTrapper;
impl MegaHTrapper {
  const HEAL: f32 = 50.0;

  const HEAL_TRAP: BulletModel = BulletModel {
    bbox: RPoly::polygon(1.28, 3).starred(),
    damage: 2.0,
    modules: &[mod_!(Trap), mod_!(BasicDamage), mod_!(Mend::new(Self::HEAL))],
    ..HTrapper::HEAL_TRAP
  };
}
impl TankFactory for MegaHTrapper {
  const MODEL: TankModel = TankModel {
    mid: 36,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER.with(role::SUPPORT)),
    cadence: 1.98,
    cannons: &[
      CannonModel { bullet: &Self::HEAL_TRAP, period: 4, kickback: 10.0, ..MegaTrapper::CANNON },
      CannonModel {
        dist: Vec2::new(55.0, 0.0),
        bbox: IPoly::trapezoid(30.0, 42.0, 63.0),
        bullet: &Standard::TRAP,
        secondary: true,
        kickback: 0.5,
        ..Standard::aimed(180.0)
      },
    ],
    ..Standard::TANK
  };
}

pub struct Bastion;
impl Bastion {
  const LAUNCHER: CannonModel = CannonModel {
    dist: Vec2::new(36.0, 0.0),
    bbox: IPoly::barrel(72.0, 36.0),
    parts: &[CannonPart { offset: Vec2::new(48.0, 0.0), bbox: IPoly::trapezoid(24.0, 36.0, 61.2) }],
    bullet: &HTrapper::TRAP,
    ..Standard::CANNON
  };

  const BULLET: BulletModel = BulletModel { damage: 0.4, ..Standard::AUTO_BULLET };

  const CANNON: CannonModel = CannonModel {
    dist: Vec2::new(24.0, 0.0),
    bbox: IPoly::barrel(48.0, 25.2),
    bullet: &Self::BULLET,
    ..Standard::AUTO_CANNON
  };

  const fn launcher(angle: f32, secondary: bool) -> CannonModel {
    CannonModel { angle_offset: Angle::new(angle), secondary, ..Self::LAUNCHER }
  }

  const fn turret(x: f32, y: f32) -> TurretModel {
    TurretModel { offset: Vec2::new(x, y), radius: 21.0, cannons: &[Self::CANNON], ..Standard::AUTO_TURRET }
  }
}
impl TankFactory for Bastion {
  const MODEL: TankModel = TankModel {
    mid: 41,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER.with(role::SUPPORT)),
    bbox: RPoly::circle(60.0),
    cadence: 1.2,
    modules: standard_mods!(true, mod_!(AutoTurrets::new(Standard::AUTO_SIGHT))),
    cannons: &[
      Self::launcher(0.0, false),
      Self::launcher(90.0, false),
      Self::launcher(180.0, false),
      Self::launcher(-90.0, false),
      Self::launcher(45.0, true),
      Self::launcher(135.0, true),
      Self::launcher(-135.0, true),
      Self::launcher(-45.0, true),
    ],
    turrets: &[Self::turret(26.0, 0.0), Self::turret(-13.0, 22.52), Self::turret(-13.0, -22.52)],
    ..Standard::TANK
  };
}
