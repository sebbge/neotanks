use super::base::Entity;
use super::{ShapeData, ShapeModule};
use crate::types::geo::Angle;
use crate::types::{Incr, Mass, Xp};

pub use super::Shape;
pub use crate::entity::base::module::mod_;
pub use crate::types::geo::{IPoly, RPoly, Vec2};
pub struct ShapeModel {
  pub name: &'static str,
  pub mass: f32,
  pub bbox: RPoly,
  pub color: u32,

  pub max_health: f32,
  pub damage: f32,
  pub xp_value: Xp,

  pub min_speed: f32,
  pub max_speed: f32,

  pub modules: &'static [fn() -> Box<dyn ShapeModule>],
}
impl ShapeModel {
  pub fn create(&self, pos: Vec2) -> Shape {
    use rand::Rng;
    let mut rng = rand::rng();

    assert!(self.min_speed < self.max_speed, "min_speed ({}) must be < max_speed ({})", self.min_speed, self.max_speed);

    Shape {
      data: ShapeData {
        name: self.name.to_string(),
        base: Entity {
          id: 0,
          pos,
          vel: Vec2::ZERO,
          angle: Angle::random(&mut rng),
          mass: Mass::new(self.mass),
          color: self.color,
          health: self.max_health,
          max_health: Incr::new(self.max_health),
          damage: Incr::new(self.damage),
          bbox: self.bbox.clone(),
        },
        xp: self.xp_value,
        spin_speed: rng.random_range(self.min_speed..self.max_speed),
        drift_angle: Angle::random(&mut rng),

        t_death: Shape::DEATH_TIMER,
        t_hit: 0.0,
      },
      modules: self.modules.iter().map(|m| m()).collect(),
    }
  }
}

pub trait ShapeFactory {
  const MODEL: ShapeModel;

  type Params;
  fn spawn(params: Self::Params) -> Shape;
}
