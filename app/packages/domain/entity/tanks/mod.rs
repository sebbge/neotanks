use super::bullets::mods::*;
use super::common::mods::*;
use engine::meta::bullet_factory::*;
use engine::meta::tank_factory::*;
pub mod mods;
use mods::*;

macro_rules! standard_mods {
  ($movement:expr) => {
    &[
      mod_!(BasicMovement($movement)),
      mod_!(BasicDamage),
      mod_!(Recoil(1.0)),
      mod_!(HealthRegen),
      mod_!(MaxHealth),
      mod_!(BodyDamage),
      mod_!(BulletSpeed),
      mod_!(BulletPenetration),
      mod_!(BulletDamage),
      mod_!(Reload),
      mod_!(MovementSpeed),
    ]
  };
}

pub mod role {
  use engine::meta::tank_factory::Tags;

  pub const SPRAY: Tags = Tags(1 << 0);
  pub const CLOSE: Tags = Tags(1 << 1);
  pub const SNIPER: Tags = Tags(1 << 2);
  pub const HEAVY: Tags = Tags(1 << 3);
  pub const FLANK: Tags = Tags(1 << 4);
  pub const MELEE: Tags = Tags(1 << 5);
  pub const TRAPPER: Tags = Tags(1 << 6);
  pub const DRONES: Tags = Tags(1 << 7);
  pub const BOSS: Tags = Tags(1 << 8);
}

struct Standard;
impl Standard {
  const BULLET: BulletModel = BulletModel {
    bbox: RPoly::circle(1.0),
    speed: 1.0,
    health: 1.0,
    damage: 1.0,
    lifetime: 1.0,
    absorb: 1.0,
    weak: false,
    modules: &[mod_!(Projectile), mod_!(BasicDamage)],
  };

  const CANNON: CannonModel = CannonModel {
    dist: Vec2::new(46.0, 0.0),
    angle_offset: Angle::new(0.0),
    bbox: IPoly::rectangle(49.0),
    parts: &[],
    secondary: false,
    bullet: &Self::BULLET,
    pellets: 1,
    spread: 0.08,
    kickback: 1.0,
    max_alive_bullets: None,
    retract: 0.2,
  };

  const STATS: &[StatDef] = &[
    StatDef { id: stat::REGEN, max: 7 },
    StatDef { id: stat::HEALTH, max: 7 },
    StatDef { id: stat::BODY, max: 7 },
    StatDef { id: stat::BULLET_SPEED, max: 7 },
    StatDef { id: stat::PENETRATION, max: 7 },
    StatDef { id: stat::DAMAGE, max: 7 },
    StatDef { id: stat::RELOAD, max: 7 },
    StatDef { id: stat::SPEED, max: 7 },
  ];

  const TANK: TankModel = TankModel {
    mid: 0,
    traits: TankTraits::PLAYABLE,
    stats: Self::STATS,
    bbox: RPoly::circle(50.0),
    fov: TankFov::Nearest.scale(),
    max_health: 50.0,
    cadence: 0.6,
    speed: 1.0,
    absorb: 1.0,
    modules: standard_mods!(true),
    cannons: &[Self::CANNON],
  };

  const fn aimed(angle: f32) -> CannonModel {
    CannonModel { angle_offset: Angle::new(angle), ..Self::CANNON }
  }
}

// ============================ //
// # classifications
mod a;
pub use a::*;
mod b;
pub use b::*;
mod c;
pub use c::*;
mod dev;
pub use dev::*;

// ============================ //
// # utils
#[allow(unused)]
pub enum TankFov {
  Nearest,
  Near,
  Mid,
  Far,
  Furthest,
}
impl TankFov {
  pub const fn scale(&self) -> f32 {
    const SYNC_BASE_FOV: f32 = 0.55;

    match self {
      Self::Nearest => SYNC_BASE_FOV,
      Self::Near => 0.495,
      Self::Mid => 0.44,
      Self::Far => 0.385,
      Self::Furthest => 0.33,
    }
  }
}
