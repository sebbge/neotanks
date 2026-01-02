use super::{TankColor, TankFov, behaviors};
use engine::{
  entity::{
    base::{BoundingBox, IPoly},
    bullet::BulletModel,
    tank::{Tank, TankFactory, TankModel, cannon::CannonModel},
  },
  types::{Angle, Id, Vec2},
};

pub struct Cell(pub Tank);
impl TankFactory for Cell {
  const MODEL: TankModel = TankModel {
    mid: 0,
    from_mid: None,

    mass: 5.0,
    max_health: 100.0,
    damage: 10.0,
    bbox: BoundingBox::circle(24.0),
    initial_fov: TankFov::Nearest.scale(),
    cadence: 0.6,

    behaviors: &[&behaviors::BasicMovement(false), &behaviors::BasicDamage],
    cannons: &[],
  };

  type Params = (Id, Vec2, String);
  fn new((id, pos, name): Self::Params) -> Self {
    use rand::Rng;
    let mut rng = rand::rng();

    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    let tank = Self::MODEL.create(id, pos, name, color, 0);
    Self(tank)
  }
}
