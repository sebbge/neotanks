use super::*;
// ============================ //

pub struct TripleShot;
impl TripleShot {
  const BULLET: BulletModel = BulletModel { damage: 0.7, ..Standard::BULLET };
}
impl TankFactory for TripleShot {
  const MODEL: TankModel = TankModel {
    mid: 3,
    traits: TankTraits::PLAYABLE.tagged(role::SPRAY),
    cannons: &[
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(-45.0) },
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(45.0) },
      CannonModel { bullet: &Self::BULLET, ..Standard::aimed(0.0) },
    ],
    ..Standard::TANK
  };
}

pub struct QuadTank;
impl QuadTank {
  const BULLET: BulletModel = BulletModel { damage: 0.75, ..Standard::BULLET };
}
impl TankFactory for QuadTank {
  const MODEL: TankModel = TankModel {
    mid: 4,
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

pub struct TriAngle;
impl TriAngle {
  const THRUST: BulletModel = BulletModel { damage: 0.2, lifetime: 0.5, ..Standard::BULLET };

  const fn thruster(angle: f32) -> CannonModel {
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
    traits: TankTraits::PLAYABLE.tagged(role::FLANK.with(role::MELEE)),
    cannons: &[CannonModel { kickback: 0.2, ..Standard::CANNON }, Self::thruster(210.0), Self::thruster(150.0)],
    ..Standard::TANK
  };
}

pub struct Destroyer;
impl TankFactory for Destroyer {
  const MODEL: TankModel = TankModel {
    mid: 10,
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

pub struct Assassin;
impl TankFactory for Assassin {
  const MODEL: TankModel = TankModel {
    mid: 15,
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
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER),
    cadence: 0.9,
    cannons: &[Self::CANNON],
    ..Standard::TANK
  };
}

pub struct Sentry;
impl Sentry {
  const fn launcher(angle: f32) -> CannonModel {
    CannonModel { angle_offset: Angle::new(angle), bullet: &HTrapper::TRAP, ..Trapper::CANNON }
  }
}
impl TankFactory for Sentry {
  const MODEL: TankModel = TankModel {
    mid: 40,
    traits: TankTraits::PLAYABLE.tagged(role::TRAPPER.with(role::SUPPORT)),
    cadence: 0.9,
    modules: standard_mods!(true, mod_!(AutoTurrets::new(Standard::AUTO_SIGHT))),
    cannons: &[Self::launcher(0.0), Self::launcher(90.0), Self::launcher(180.0), Self::launcher(-90.0)],
    turrets: &[Standard::AUTO_TURRET],
    ..Standard::TANK
  };
}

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
    traits: TankTraits::PLAYABLE.tagged(role::DRONES),
    fov: TankFov::Near.scale(),
    cadence: 3.6,
    cannons: &[Self::spawner(90.0), Self::spawner(-90.0)],
    ..Standard::TANK
  };
}
