use super::*;
// ============================ //

/// ![Basic](https://localhost:5174/tank/Basic.png)
pub struct Basic;
impl TankFactory for Basic {
  const MODEL: TankModel = Standard::TANK;
}

/// ![Twin](https://localhost:5174/tank/Twin.png)
pub struct Twin;
impl Twin {
  const BULLET: BulletModel = BulletModel { health: 0.9, damage: 0.65, ..Standard::BULLET };
  const CANNON: CannonModel = CannonModel { bullet: &Self::BULLET, kickback: 0.75, ..Standard::CANNON };
}
impl TankFactory for Twin {
  const MODEL: TankModel = TankModel {
    mid: 1,
    class: TankClass::A,
    traits: TankTraits::PLAYABLE.tagged(role::SPRAY),
    cannons: &[
      CannonModel { dist: Vec2::new(46.0, -26.0), ..Self::CANNON },
      CannonModel { dist: Vec2::new(46.0, 26.0), secondary: true, ..Self::CANNON },
    ],
    ..Standard::TANK
  };
}

/// ![Sniper](https://localhost:5174/tank/Sniper.png)
pub struct Sniper;
impl TankFactory for Sniper {
  const MODEL: TankModel = TankModel {
    mid: 6,
    class: TankClass::A,
    traits: TankTraits::PLAYABLE.tagged(role::SNIPER),
    fov: TankFov::Mid.scale(),
    cadence: 0.9,
    cannons: &[CannonModel {
      dist: Vec2::new(55.0, 0.0),
      bullet: &BulletModel { speed: 1.5, ..Standard::BULLET },
      spread: 0.024,
      kickback: 3.0,
      ..Standard::CANNON
    }],
    ..Standard::TANK
  };
}

/// ![MachineGun](https://localhost:5174/tank/MachineGun.png)
pub struct MachineGun;
impl TankFactory for MachineGun {
  const MODEL: TankModel = TankModel {
    mid: 7,
    class: TankClass::A,
    traits: TankTraits::PLAYABLE.tagged(role::SPRAY.with(role::CLOSE)),
    cadence: 0.3,
    cannons: &[CannonModel {
      bbox: IPoly::trapezoid(98.0, 42.0, 71.4),
      bullet: &BulletModel { damage: 0.7, ..Standard::BULLET },
      spread: 0.24,
      ..Standard::CANNON
    }],
    ..Standard::TANK
  };
}

/// ![FlankGuard](https://localhost:5174/tank/FlankGuard.png)
pub struct FlankGuard;
impl TankFactory for FlankGuard {
  const MODEL: TankModel = TankModel {
    mid: 8,
    class: TankClass::A,
    traits: TankTraits::PLAYABLE.tagged(role::FLANK),
    cannons: &[Standard::CANNON, CannonModel { dist: Vec2::new(40.0, 0.0), ..Standard::aimed(180.0) }],
    ..Standard::TANK
  };
}
