use super::*;

pub struct ArenaCloser(pub Tank);
impl TankFactory for ArenaCloser {
  const ID: ModelId = 777;
  const MODEL: TankModel = TankModel {
    mid: Self::ID,
    mass: 0.0,
    bbox: RPoly::circle(72.0),
    fov: TankFov::Furthest.scale(),

    max_health: 9999.0,
    regen_speed: 2.0,
    damage: 0.0,
    cadence: 0.4,
    acceleration: 600.0,
    max_speed: 400.0,

    behaviors: &[&behaviors::BasicMovement(false), &behaviors::Invincible],
    cannons: &[CannonModel {
      dist: Vec2::new(20.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(72.0),

      secondary: false,
      bullet: &BulletModel {
        id: crate::bullet_id,
        weak: false,
        speed: 800.0,
        speed_salt: 0.0,
        health: 10.0,
        health_salt: 0.0,
        damage: 300.0,
        damage_salt: 0.0,
        mass: 1.0,
        bbox: RPoly::circle(32.0),

        behaviors: &[&behaviors::bullet::Projectile],
      },
      pellets: 1,
      spread: 0.0,
      vel_inheritance: 0.0,
      retract: 0.1,
    }],
  };

  fn spawn(id: Id, pos: Vec2, name: String) -> Tank {
    let color = TankColor::Yellow as u32;
    Self::MODEL.create(id, pos, name, color, 20000)
  }
}
