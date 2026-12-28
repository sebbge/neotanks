use super::*;
// ============================ //

/// ![TripleShot](https://localhost:5174/tank/TripleShot.png)
pub struct TripleShot;
impl TripleShot {
  const BULLET: BulletModel = BulletModel { damage: 0.7, ..Standard::BULLET };
}
impl TankFactory for TripleShot {
  const MODEL: TankModel = TankModel {
    mid: 3,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::SPRAY),
    cannons: &[
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(-45.0) },
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(45.0) },
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(0.0) },
    ],
    ..Standard::TANK
  };
}

/// ![QuadTank](https://localhost:5174/tank/QuadTank.png)
pub struct QuadTank;
impl QuadTank {
  const BULLET: BulletModel = BulletModel { damage: 0.75, ..Standard::BULLET };
}
impl TankFactory for QuadTank {
  const MODEL: TankModel = TankModel {
    mid: 4,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::FLANK),
    cannons: &[
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(180.0) },
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(-90.0) },
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(90.0) },
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(0.0) },
    ],
    ..Standard::TANK
  };
}

/// ![TriAngle](https://localhost:5174/tank/TriAngle.png)
pub struct TriAngle;
impl TriAngle {
  const THRUST: BulletModel = BulletModel { damage: 0.2, lifetime: 0.5, ..Standard::BULLET };

  pub(super) const fn thruster(angle: f32) -> CannonModel {
    CannonModel {
      dist: Vec2::new(40.0, 0.0),
      secondary: true,
      bullet: &Self::THRUST,
      kickback: 2.5,
      ..Standard::aimed(angle)
    }
  }
}
impl TankFactory for TriAngle {
  const MODEL: TankModel = TankModel {
    mid: 9,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::FLANK.with(role::MELEE)),
    cannons: &[CannonModel { kickback: 0.2, ..Standard::CANNON }, Self::thruster(210.0), Self::thruster(150.0)],
    ..Standard::TANK
  };
}

/// ![Destroyer](https://localhost:5174/tank/Destroyer.png)
pub struct Destroyer;
impl TankFactory for Destroyer {
  const MODEL: TankModel = TankModel {
    mid: 10,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::HEAVY),
    cadence: 2.4,
    cannons: &[CannonModel {
      dist: Vec2::new(47.5, 0.0),
      bbox: IPoly::barrel(95.0, 71.4),
      bullet: &BulletModel { speed: 0.7, health: 2.0, damage: 3.0, absorb: 0.1, ..Standard::BULLET },
      kickback: 15.0,
      ..Standard::CANNON
    }],
    ..Standard::TANK
  };
}

/// ![TwinFlank](https://localhost:5174/tank/TwinFlank.png)
pub struct TwinFlank;
impl TwinFlank {
  const BULLET: BulletModel = BulletModel { damage: 0.5, ..Standard::BULLET };

  const fn cannon(angle: f32, side: f32, secondary: bool) -> CannonModel {
    CannonModel { dist: Vec2::new(46.0, side), secondary, bullet: &Self::BULLET, ..Standard::aimed(angle) }
  }
}
impl TankFactory for TwinFlank {
  const MODEL: TankModel = TankModel {
    mid: 13,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::FLANK),
    cannons: &[
      Self::cannon(0.0, -26.0, false),
      Self::cannon(0.0, 26.0, true),
      Self::cannon(180.0, -26.0, false),
      Self::cannon(180.0, 26.0, true),
    ],
    ..Standard::TANK
  };
}

/// ![Assassin](https://localhost:5174/tank/Assassin.png)
pub struct Assassin;
impl TankFactory for Assassin {
  const MODEL: TankModel = TankModel {
    mid: 15,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::SNIPER),
    fov: TankFov::Far.scale(),
    cadence: 1.2,
    cannons: &[CannonModel {
      dist: Vec2::new(46.0, 0.0),
      bullet: &BulletModel { speed: 1.5, ..Standard::BULLET },
      spread: 0.024,
      kickback: 3.0,
      ..Standard::CANNON
    }],
    ..Standard::TANK
  };
}

/// ![Trapper](https://localhost:5174/tank/Trapper.png)
pub struct Trapper;
impl Trapper {
  pub(super) const CANNON: CannonModel = CannonModel {
    dist: Vec2::new(30.0, 0.0),
    bbox: IPoly::barrel(60.0, 42.0),
    parts: &[CannonPart { offset: Vec2::new(40.0, 0.0), bbox: IPoly::trapezoid(20.0, 42.0, 71.4) }],
    bullet: &Standard::TRAP,
    ..Standard::CANNON
  };
}
impl TankFactory for Trapper {
  const MODEL: TankModel = TankModel {
    mid: 31,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER),
    cadence: 0.9,
    cannons: &[Self::CANNON],
    ..Standard::TANK
  };
}

/// ![Overseer](https://localhost:5174/tank/Overseer.png)
pub struct Overseer;
impl Overseer {
  const DRONE: BulletModel = BulletModel {
    bbox: RPoly::polygon(1.0, 3),
    speed: 0.8,
    health: 2.0,
    damage: 0.7,
    lifetime: 10.0,
    modules: &[mod_!(Drone::controlled(900.0)), mod_!(BasicDamage)],
    ..Standard::BULLET
  };

  const fn spawner(angle: f32) -> CannonModel {
    CannonModel {
      dist: Vec2::new(35.0, 0.0),
      bbox: IPoly::trapezoid(70.0, 42.0, 71.4),
      bullet: &Self::DRONE,
      max_alive_bullets: Some(4),
      retract: 0.1,
      ..Standard::aimed(angle)
    }
  }
}
impl TankFactory for Overseer {
  const MODEL: TankModel = TankModel {
    mid: 11,
    class: TankClass::B,
    traits: TankTraits::PLAYABLE.tagged(role::DRONES),
    fov: TankFov::Near.scale(),
    cadence: 3.6,
    cannons: &[Self::spawner(90.0), Self::spawner(-90.0)],
    ..Standard::TANK
  };
}
