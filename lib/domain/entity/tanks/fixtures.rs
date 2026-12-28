use super::*;

impl Dominator {
  pub const SIGHT: f32 = 2000.0;

  const TANK: TankModel = TankModel {
    mid: 45,
    class: TankClass::F,
    traits: TankTraits::special(Paint::Rgb(0xC0C0C0)).teamed(),
    stats: &[],
    bbox: RPoly::circle(160.0),
    fov: TankFov::Nearest.scale(),
    max_health: 6000.0,
    body_damage: 10.0,
    cadence: 0.6,
    speed: 0.0,
    absorb: 0.0,
    modules: &[mod_!(BasicDamage), mod_!(HealthRegen), mod_!(Dominator), mod_!(TurretAI::new(Self::SIGHT))],
    cannons: &[],
    turrets: &[],
  };
}

/// ![DestroyerDominator](https://localhost:5174/tank/DestroyerDominator.png)
pub struct DestroyerDominator;
impl TankFactory for DestroyerDominator {
  const MODEL: TankModel = TankModel {
    cadence: 1.8,
    cannons: &[CannonModel {
      dist: Vec2::new(128.0, 0.0),
      bbox: IPoly::barrel(256.0, 112.0),
      bullet: &BulletModel { health: 100.0, damage: 10.0, absorb: 0.1, ..Standard::BULLET },
      kickback: 0.0,
      ..Standard::CANNON
    }],
    ..Dominator::TANK
  };
}

/// ![GunnerDominator](https://localhost:5174/tank/GunnerDominator.png)
pub struct GunnerDominator;
impl GunnerDominator {
  const BULLET: BulletModel = BulletModel { bbox: RPoly::circle(0.6), health: 5.0, speed: 1.2, ..Standard::BULLET };

  const fn gunner(y: f32, length: f32, secondary: bool) -> CannonModel {
    CannonModel {
      dist: Vec2::new(length / 2.0, y),
      bbox: IPoly::barrel(length, 56.0),
      bullet: &Self::BULLET,
      secondary,
      kickback: 0.0,
      ..Standard::CANNON
    }
  }
}
impl TankFactory for GunnerDominator {
  const MODEL: TankModel = TankModel {
    mid: 46,
    cadence: 0.18,
    cannons: &[Self::gunner(-19.2, 240.0, true), Self::gunner(19.2, 240.0, true), Self::gunner(0.0, 256.0, false)],
    ..Dominator::TANK
  };
}

/// ![TrapperDominator](https://localhost:5174/tank/TrapperDominator.png)
pub struct TrapperDominator;
impl TrapperDominator {
  const TRAP: BulletModel = BulletModel { health: 20.0, damage: 3.0, speed: 4.0, lifetime: 3.2, ..Standard::TRAP };

  const LAUNCHER: &[CannonPart] =
    &[CannonPart { offset: Vec2::new(112.0, 0.0), bbox: IPoly::trapezoid(32.0, 67.2, 114.24) }];

  const fn launcher(angle: f32) -> CannonModel {
    CannonModel {
      dist: Vec2::new(96.0, 0.0),
      bbox: IPoly::barrel(192.0, 67.2),
      parts: Self::LAUNCHER,
      bullet: &Self::TRAP,
      kickback: 0.0,
      ..Standard::aimed(angle)
    }
  }
}
impl TankFactory for TrapperDominator {
  const MODEL: TankModel = TankModel {
    mid: 47,
    cadence: 0.9,
    modules: &[
      mod_!(BasicDamage),
      mod_!(HealthRegen),
      mod_!(Dominator),
      mod_!(TurretAI::new(Dominator::SIGHT)),
      mod_!(AutoFire),
    ],
    cannons: &[
      Self::launcher(0.0),
      Self::launcher(45.0),
      Self::launcher(90.0),
      Self::launcher(135.0),
      Self::launcher(180.0),
      Self::launcher(225.0),
      Self::launcher(270.0),
      Self::launcher(315.0),
    ],
    ..Dominator::TANK
  };
}

pub struct BaseDrones<const N: u8>;
impl<const N: u8> BaseDrones<N> {
  const SIGHT: f32 = 1800.0;

  const DRONE: BulletModel = BulletModel {
    bbox: RPoly::polygon(1.0, 3),
    health: 1000.0,
    speed: 2.7,
    modules: &[mod_!(Drone::guard(Self::SIGHT)), mod_!(BasicDamage)],
    ..Standard::BULLET
  };
}
impl<const N: u8> TankFactory for BaseDrones<N> {
  const MODEL: TankModel = TankModel {
    mid: 900,
    class: None,
    traits: TankTraits::GHOST,
    stats: &[],
    bbox: RPoly::circle(50.0),
    fov: TankFov::Nearest.scale(),
    max_health: 1.0,
    body_damage: 0.0,
    cadence: 0.6,
    speed: 0.0,
    absorb: 0.0,
    modules: &[mod_!(Invincible), mod_!(AutoFire)],
    cannons: &[CannonModel {
      dist: Vec2::ZERO,
      bbox: IPoly::trapezoid(95.0, 42.0, 42.0),
      bullet: &Self::DRONE,
      max_alive_bullets: Some(N),
      spread: 0.0,
      kickback: 0.0,
      ..Standard::CANNON
    }],
    turrets: &[],
  };
}
