use super::*;
// ============================ //

/// ![ArenaCloser](https://localhost:5174/tank/ArenaCloser.png)
pub struct ArenaCloser;
impl ArenaCloser {
  pub const PAINT: Paint = Paint::Rgb(0xFFD93D);
  const GUARD: Claim = Claim { speed: 26.0, max: 24, modules: &[mod_!(Drone::guard(1500.0)), mod_!(BasicDamage)] };

  pub fn hunting(tid: u32, pos: Vec2, name: String) -> Tank {
    let mut closer = Self::spawn(tid, pos, name);
    closer.prepend_module(Box::new(Hunter));
    closer
  }
}
impl TankFactory for ArenaCloser {
  const MODEL: TankModel = TankModel {
    mid: 777,
    class: TankClass::F,
    traits: TankTraits::special(Self::PAINT).tagged(role::BOSS).rigid(),
    stats: &[],
    bbox: RPoly::circle(150.0),
    fov: TankFov::Furthest.scale(),
    max_health: 9999.0,
    body_damage: 8.0,
    cadence: 0.4,
    speed: 2.0,
    absorb: 0.0,
    modules: &[
      mod_!(BasicMovement(false)),
      mod_!(Invincible),
      mod_!(PushShapes),
      mod_!(Convert { into: &Self::GUARD, odds: &[("Crasher", 1.0)], default: 0.25 }),
    ],
    cannons: &[CannonModel {
      dist: Vec2::new(42.0, 0.0),
      bbox: IPoly::rectangle(150.0),
      bullet: &BulletModel {
        bbox: RPoly::circle(1.03),
        speed: 3.0,
        health: 2.0,
        damage: 64.0,
        lifetime: 999.0,
        modules: &[mod_!(Projectile)],
        ..Standard::BULLET
      },
      spread: 0.0,
      retract: 0.1,
      ..Standard::CANNON
    }],
    turrets: &[],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    Self::MODEL.create(tid, pos, name, 20000)
  }
}
