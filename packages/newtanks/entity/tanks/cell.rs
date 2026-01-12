use super::*;

pub struct Cell(pub Tank);
impl TankFactory for Cell {
  const ID: ModelId = 0;
  const MODEL: TankModel = TankModel {
    mid: Self::ID,
    mass: 5.0,
    max_health: 100.0,
    damage: 10.0,
    bbox: RPoly::circle(16.0),
    initial_fov: TankFov::Nearest.scale(),
    cadence: 0.6,

    behaviors: &[&behaviors::BasicMovement(false), &behaviors::BasicDamage],
    cannons: &[],
  };

  fn spawn(id: Id, pos: Vec2, name: String) -> Tank {
    use rand::Rng;
    let mut rng = rand::rng();

    let color = [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32;
    Self::MODEL.create(id, pos, name, color, 0)
  }
}
