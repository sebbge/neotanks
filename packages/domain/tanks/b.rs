use super::*;
// ============================ //

pub struct TripleShot;
impl TankFactory for TripleShot {
  const MODEL: TankModel = TankModel {
    mid: 3,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    regen_speed: 2.0,
    cadence: 0.6,
    acceleration: 765.0,
    max_speed: 306.0,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(-45.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.7,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(45.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.7,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.7,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
    ],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}

pub struct QuadTank;
impl TankFactory for QuadTank {
  const MODEL: TankModel = TankModel {
    mid: 4,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    regen_speed: 2.0,
    cadence: 0.6,
    acceleration: 765.0,
    max_speed: 306.0,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(180.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.75,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(-90.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.75,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(90.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.75,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.75,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
    ],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}

pub struct TriAngle;
impl TankFactory for TriAngle {
  const MODEL: TankModel = TankModel {
    mid: 9,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    regen_speed: 2.0,
    cadence: 0.6,
    acceleration: 765.0,
    max_speed: 306.0,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[
      CannonModel {
        dist: Vec2::new(20.0, 0.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 1.0,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(17.0, 0.0),
        angle_offset: Angle::new(210.0),
        bbox: IPoly::rectangle(20.0),

        secondary: true,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.2,
          lifetime: 0.5,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(17.0, 0.0),
        angle_offset: Angle::new(150.0),
        bbox: IPoly::rectangle(20.0),

        secondary: true,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 1.0,
          damage: 0.2,
          lifetime: 0.5,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
    ],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}

pub struct Destroyer;
impl TankFactory for Destroyer {
  const MODEL: TankModel = TankModel {
    mid: 10,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    regen_speed: 2.0,
    cadence: 2.4,
    acceleration: 765.0,
    max_speed: 306.0,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[CannonModel {
      dist: Vec2::new(20.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(40.0),

      secondary: false,
      bullet: &BulletModel {
        bbox: RPoly::circle(1.0),
        speed: 0.7,
        health: 2.0,
        damage: 3.0,
        lifetime: 1.0,
        absorb: 0.1,
        weak: false,
        modules: &[mod_!(Projectile)],
      },
      pellets: 1,
      spread: 0.08,
      vel_inheritance: 0.0,
      retract: 0.2,
    }],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}

const TWIN_FLANK_BULLET: BulletModel = BulletModel {
  bbox: RPoly::circle(1.0),
  speed: 1.0,
  health: 1.0,
  damage: 0.5,
  lifetime: 1.0,
  absorb: 1.0,
  weak: false,
  modules: &[mod_!(Projectile)],
};
pub struct TwinFlank;
impl TankFactory for TwinFlank {
  const MODEL: TankModel = TankModel {
    mid: 13,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    regen_speed: 2.0,
    cadence: 0.6,
    acceleration: 765.0,
    max_speed: 306.0,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[
      CannonModel {
        dist: Vec2::new(20.0, -12.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(24.0),
        secondary: false,
        bullet: &TWIN_FLANK_BULLET,
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, 12.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(24.0),
        secondary: true,
        bullet: &TWIN_FLANK_BULLET,
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, -12.0),
        angle_offset: Angle::new(180.0),
        bbox: IPoly::rectangle(24.0),
        secondary: false,
        bullet: &TWIN_FLANK_BULLET,
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(20.0, 12.0),
        angle_offset: Angle::new(180.0),
        bbox: IPoly::rectangle(24.0),
        secondary: true,
        bullet: &TWIN_FLANK_BULLET,
        pellets: 1,
        spread: 0.08,
        vel_inheritance: 0.0,
        retract: 0.2,
      },
    ],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}

pub struct Assassin;
impl TankFactory for Assassin {
  const MODEL: TankModel = TankModel {
    mid: 15,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Far.scale(),

    max_health: 50.0,
    regen_speed: 2.0,
    cadence: 1.2,
    acceleration: 765.0,
    max_speed: 306.0,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[CannonModel {
      dist: Vec2::new(25.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(24.0),

      secondary: false,
      bullet: &BulletModel {
        bbox: RPoly::circle(1.0),
        speed: 1.5,
        health: 1.0,
        damage: 1.0,
        lifetime: 1.0,
        absorb: 1.0,
        weak: false,
        modules: &[mod_!(Projectile)],
      },
      pellets: 1,
      spread: 0.024,
      vel_inheritance: 0.0,
      retract: 0.2,
    }],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();
    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(tid, pos, name, color, 0)
  }
}
