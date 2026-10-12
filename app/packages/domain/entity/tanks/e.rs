use super::*;
// ============================ //

/// ![Bastion](https://localhost:5174/tank/Bastion.png)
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
    class: TankClass::E,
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

/// ![HBastion](https://localhost:5174/tank/HBastion.png)
pub struct HBastion;
impl HBastion {
  const fn launcher(angle: f32) -> CannonModel {
    CannonModel { dist: Vec2::new(65.0, 0.0), angle_offset: Angle::new(angle), ..HSentry::LAUNCHER }
  }
}
impl TankFactory for HBastion {
  const MODEL: TankModel = TankModel {
    mid: 43,
    cadence: HSentry::RELOAD,
    cannons: &[
      Self::launcher(0.0),
      Self::launcher(90.0),
      Self::launcher(180.0),
      Self::launcher(-90.0),
      Self::launcher(45.0),
      Self::launcher(135.0),
      Self::launcher(-135.0),
      Self::launcher(-45.0),
    ],
    ..Bastion::MODEL
  };
}
