use super::base::{Entity, Increaseable};
use super::{Shape, ShapeData};
use crate::types::geo::{Angle, RPoly, Vec2};
use crate::types::{Id, Mass, Xp};

pub struct ShapeModel {
  pub id: fn() -> Id,
  pub name: &'static str,
  pub mass: f32,
  pub color: u32,
  pub max_health: f32,
  pub damage: f32,
  pub bbox: RPoly,
  pub xp_value: Xp,
  pub min_speed: f32,
  pub max_speed: f32,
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
          id: (self.id)(),
          pos,
          vel: Vec2::ZERO,
          angle: Angle::random(&mut rng),
          mass: Mass::new(self.mass),
          color: self.color,
          health: self.max_health,
          max_health: Increaseable::new(self.max_health),
          damage: Increaseable::new(self.damage),
          bbox: self.bbox.clone(),
        },
        xp: self.xp_value,
        spin_speed: rng.random_range(self.min_speed..self.max_speed),
        drift_angle: Angle::random(&mut rng),
        drift_timer: rng.random_range(3.0..8.0),
        death_timer: Shape::DEATH_TIMER,
      },
    }
  }
}

pub trait ShapeFactory {
  const MODEL: ShapeModel;

  type Params;
  fn new(params: Self::Params) -> Self;
}
