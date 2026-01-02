use super::base::{BoundingBox, Entity, Increaseable};
use super::{Shape, ShapeData};
use crate::types::{Id, Mass, Vec2, Xp};

pub struct ShapeModel {
  pub id: fn() -> Id,
  pub name: &'static str,
  pub mass: f32,
  pub color: u32,
  pub max_health: f32,
  pub damage: f32,
  pub bbox: BoundingBox,
  pub xp_value: Xp,
  pub min_speed: f32,
  pub max_speed: f32,
}
impl ShapeModel {
  pub fn create(&self, pos: Vec2) -> Shape {
    use rand::Rng;
    use std::f32::consts::TAU;
    let mut rng = rand::rng();

    assert!(self.min_speed < self.max_speed, "min_speed ({}) must be < max_speed ({})", self.min_speed, self.max_speed);

    Shape {
      data: ShapeData {
        name: self.name.to_string(),
        base: Entity {
          id: (self.id)(),
          pos,
          vel: Vec2::ZERO,
          angle: rng.random_range(0.0..TAU),
          mass: Mass::new(self.mass),
          color: self.color,
          health: self.max_health,
          max_health: Increaseable::new(self.max_health),
          damage: Increaseable::new(self.damage),
          bbox: self.bbox.clone(),
        },
        xp: self.xp_value,
        spin_speed: rng.random_range(self.min_speed..self.max_speed),
        drift_angle: rng.random_range(0.0..TAU),
        drift_timer: rng.random_range(3.0..8.0),
      },
    }
  }
}

pub trait ShapeFactory {
  const MODEL: ShapeModel;

  type Params;
  fn new(params: Self::Params) -> Self;
}
