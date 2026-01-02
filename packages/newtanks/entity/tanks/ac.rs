use super::{TankColor, TankFov, behaviors};
use engine::{
  entity::{
    base::BoundingBox,
    bullet::BulletModel,
    tank::{Tank, TankFactory, TankModel, cannon::CannonModel},
  },
  types::{Id, Vec2},
};

pub struct ArenaCloser(pub Tank);
impl TankFactory for ArenaCloser {
  const MODEL: TankModel = TankModel {
    model_id: 1,

    mass: 0.0,
    max_health: 9999.0,
    damage: 0.0,
    bbox: BoundingBox::circle(64.0),
    initial_fov: TankFov::Furthest.scale(),

    behaviors: &[&behaviors::BasicMovement(false), &behaviors::Invincible],
    cannons: &[CannonModel {
      dist: Vec2::new(80.0, 0.0),
      angle_offset: 0.0,

      bullet: &BulletModel {
        id: crate::bullet_id,
        speed: 800.0,
        speed_salt: 0.0,
        health: 10.0,
        health_salt: 0.0,
        damage: 300.0,
        damage_salt: 0.0,
        mass: 1.0,
        bbox: BoundingBox::circle(32.0),

        behaviors: &[&behaviors::bullet::Projectile],
      },
      pellets: 1,
      spread: 0.0,
      vel_inheritance: 0.0,
      cadence: 0.4,
      retract: 0.1,
    }],
  };

  type Params = (Id, Vec2, String);
  fn new((id, pos, name): Self::Params) -> Self {
    let color = TankColor::Yellow as u32;
    let tank = Self::MODEL.create(id, pos, name, color, 20000);
    Self(tank)
  }
}
