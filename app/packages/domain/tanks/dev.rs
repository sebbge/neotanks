use super::*;
// ============================ //

pub struct ArenaCloser;
impl TankFactory for ArenaCloser {
  const MODEL: TankModel = TankModel {
    mid: 777,
    bbox: RPoly::circle(150.0),
    fov: TankFov::Furthest.scale(),

    max_health: 9999.0,
    cadence: 0.4,
    acceleration: 2.0,
    max_speed: 33.3,

    modules: &[mod_!(BasicMovement(false)), mod_!(Invincible)],
    cannons: &[CannonModel {
      dist: Vec2::new(42.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(150.0),

      secondary: false,
      bullet: &BulletModel {
        bbox: RPoly::circle(67.0),
        speed: 3.0,
        health: 2.0,
        damage: 24.0,
        lifetime: 999.0,
        absorb: 1.0,

        weak: false,
        modules: &[mod_!(Projectile)],
      },
      pellets: 1,
      spread: 0.0,
      retract: 0.1,
    }],
  };

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    let color = TankColor::Yellow as u32;
    Self::MODEL.create(tid, pos, name, color, 20000)
  }
}
