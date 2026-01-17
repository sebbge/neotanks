use super::*;

pub struct Basic(pub Tank);
impl TankFactory for Basic {
  const ID: ModelId = 1;
  const MODEL: TankModel = TankModel {
    mid: Self::ID,
    mass: 5.0,
    bbox: RPoly::circle(24.0),
    fov: TankFov::Nearest.scale(),

    max_health: 100.0,
    regen_speed: 2.0,
    damage: 10.0,
    cadence: 0.6,
    acceleration: 600.0,
    max_speed: 224.0,

    behaviors: &[
      &behaviors::BasicMovement(false),
      &behaviors::BasicDamage,
      &behaviors::Upgradable,
    ],
    cannons: &[CannonModel {
      dist: Vec2::new(20.0, 0.0),
      angle_offset: Angle::new(0.0),
      bbox: IPoly::rectangle(24.0),

      secondary: false,
      bullet: &BulletModel {
        id: crate::bullet_id,
        speed: 400.0, // 325.0: base bullet speed
        speed_salt: 1.0,
        health: 1.0, // 1.0: base bullet health
        health_salt: 2.0,
        damage: 5.0, // 5.0: base bullet damage
        damage_salt: 3.0,
        mass: 24.0,
        bbox: RPoly::circle(10.0), // 12.0: base bullet radius (10.0 for basic)

        behaviors: &[&behaviors::bullet::Projectile],
      },
      pellets: 1,
      spread: 0.1,
      vel_inheritance: 0.0,
      retract: 0.2,
    }],
  };

  fn spawn(id: Id, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();

    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(id, pos, name, color, 0)
  }
}
