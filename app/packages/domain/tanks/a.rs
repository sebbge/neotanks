use super::*;
// ============================ //

pub struct Basic;
impl TankFactory for Basic {
  const MODEL: TankModel = TankModel {
    mid: 0,
    bbox: RPoly::circle(50.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    cadence: 0.6,
    acceleration: 2.55,
    max_speed: 25.5,

    modules: &[
      mod_!(BasicMovement(false)),
      mod_!(BasicDamage),
      mod_!(Upgradable),
      //# stats
      mod_!(HealthRegen),
      mod_!(MaxHealth),
      mod_!(BodyDamage),
      mod_!(BulletSpeed),
      mod_!(BulletPenetration),
      mod_!(BulletDamage),
      mod_!(Reload),
      mod_!(MovementSpeed),
    ],
    cannons: &[CannonModel {
      dist: Vec2::new(47.5, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(46.0),

      secondary: false,
      bullet: &BulletModel {
        bbox: RPoly::circle(1.0),
        speed: 1.0,
        health: 1.0,
        damage: 1.0,
        lifetime: 1.0,
        absorb: 1.0,

        weak: false,
        modules: &[mod_!(Projectile), mod_!(BasicDamage)],
      },
      pellets: 1,
      spread: 0.08,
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

pub struct Twin;
impl TankFactory for Twin {
  const MODEL: TankModel = TankModel {
    mid: 1,
    bbox: RPoly::circle(50.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    cadence: 0.6,
    acceleration: 2.55,
    max_speed: 25.5,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[
      CannonModel {
        dist: Vec2::new(47.5, -26.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(42.0),

        secondary: false,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 0.9,
          damage: 0.65,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(47.5, 26.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(42.0),

        secondary: true,
        bullet: &BulletModel {
          bbox: RPoly::circle(1.0),
          speed: 1.0,
          health: 0.9,
          damage: 0.65,
          lifetime: 1.0,
          absorb: 1.0,
          weak: false,
          modules: &[mod_!(Projectile)],
        },
        pellets: 1,
        spread: 0.08,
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

pub struct Sniper;
impl TankFactory for Sniper {
  const MODEL: TankModel = TankModel {
    mid: 6,
    bbox: RPoly::circle(50.0),
    fov: TankFov::Mid.scale(),

    max_health: 50.0,
    cadence: 0.9,
    acceleration: 2.55,
    max_speed: 25.5,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[CannonModel {
      dist: Vec2::new(55.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(42.0),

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

pub struct MachineGun;
impl TankFactory for MachineGun {
  const MODEL: TankModel = TankModel {
    mid: 7,
    bbox: RPoly::circle(50.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    cadence: 0.3,
    acceleration: 2.55,
    max_speed: 25.5,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[CannonModel {
      dist: Vec2::new(47.5, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(42.0), // TODO: trapezoidal barrel shape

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
      spread: 0.24,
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

pub struct FlankGuard;
impl TankFactory for FlankGuard {
  const MODEL: TankModel = TankModel {
    mid: 8,
    bbox: RPoly::circle(50.0),
    fov: TankFov::Nearest.scale(),

    max_health: 50.0,
    cadence: 0.6,
    acceleration: 2.55,
    max_speed: 25.5,

    modules: &[mod_!(BasicMovement(true)), mod_!(BasicDamage), mod_!(Upgradable)],
    cannons: &[
      CannonModel {
        dist: Vec2::new(47.5, 0.0),
        angle_offset: Angle::new(0.0),
        bbox: IPoly::rectangle(42.0),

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
        retract: 0.2,
      },
      CannonModel {
        dist: Vec2::new(40.0, 0.0),
        angle_offset: Angle::new(180.0),
        bbox: IPoly::rectangle(42.0),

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
