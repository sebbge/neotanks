use super::{TankColor, TankFov, behaviors};
use engine::{
  entity::{
    base::{BoundingBox, IPoly},
    bullet::BulletModel,
    tank::{Tank, TankFactory, TankModel, cannon::CannonModel},
  },
  types::{Angle, Id, Vec2},
};

pub struct Square(pub Tank);
impl TankFactory for Square {
  const MODEL: TankModel = TankModel {
    mid: 10,
    from_mid: None,

    mass: 5.0,
    max_health: 100.0,
    damage: 10.0,
    bbox: BoundingBox::square(24.0),
    initial_fov: TankFov::Nearest.scale(),
    cadence: 0.6,

    behaviors: &[&behaviors::BasicMovement(true), &behaviors::BasicDamage],
    cannons: &[
      CannonModel {
        dist: Vec2::new(25.0, 0.0),
        angle_offset: Angle::new(0.0),
        // barrel_length: 1.8,
        // barrel_width: 0.8,
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          id: crate::bullet_id,
          speed: 300.0, // 300.0: base bullet speed
          speed_salt: 1.0,
          health: 1.0, // 1.0: base bullet health
          health_salt: 2.0,
          damage: 5.0, // 5.0: base bullet damage
          damage_salt: 3.0,
          mass: 1.0,
          bbox: BoundingBox::circle(12.0), // 12.0: base bullet radius

          behaviors: &[&behaviors::bullet::Projectile],
        },
        pellets: 1,
        spread: 0.1,
        vel_inheritance: 0.0,

        retract: 0.4,
      },
      CannonModel {
        dist: Vec2::new(25.0, 0.0),
        angle_offset: Angle::new(-135.0),
        // barrel_length: 1.8,
        //barrel_width: 0.8,
        bbox: IPoly::rectangle(24.0),

        secondary: false,
        bullet: &BulletModel {
          id: crate::bullet_id,
          speed: 300.0, // 300.0: base bullet speed
          speed_salt: 1.0,
          health: 1.0, // 1.0: base bullet health
          health_salt: 2.0,
          damage: 5.0, // 5.0: base bullet damage
          damage_salt: 3.0,
          mass: 1.0,
          bbox: BoundingBox::circle(12.0), // 12.0: base bullet radius

          behaviors: &[&behaviors::bullet::Projectile],
        },
        pellets: 1,
        spread: 0.1,
        vel_inheritance: 0.0,
        retract: 0.4,
      },
    ],
  };

  type Params = (Id, Vec2, String);
  fn new((id, pos, name): Self::Params) -> Self {
    use rand::Rng;
    let mut rng = rand::rng();

    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    let tank = Self::MODEL.create(id, pos, name, color, 45000);
    Self(tank)
  }
}
