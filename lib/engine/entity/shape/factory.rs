use super::{Shape, ShapeData, ShapeModule};
use crate::entity::Entity;
use crate::types::{Angle, Incr, Paint, RPoly, Vec2};

pub struct ShapeModel {
  pub name: &'static str,
  pub bbox: RPoly,
  pub color: u32,

  pub max_health: f32,
  pub damage: f32,
  pub value: u32,

  pub absorb: f32,
  pub push: f32,

  pub min_speed: f32,
  pub max_speed: f32,

  pub modules: &'static [fn() -> Box<dyn ShapeModule>],
}
impl ShapeModel {
  pub fn create(&self) -> Shape {
    use rand::Rng;
    let mut rng = rand::rng();

    assert!(self.min_speed < self.max_speed, "min_speed ({}) must be < max_speed ({})", self.min_speed, self.max_speed);

    Shape {
      data: ShapeData {
        name: self.name.to_string(),
        base: Entity {
          id: 0,
          serial: 0,
          pos: Vec2::ZERO,
          prev_pos: Vec2::ZERO,
          vel: Vec2::from_angle(Angle::random(&mut rng)),
          paint: Paint::Rgb(self.color),
          health: self.max_health,
          max_health: Incr::new(self.max_health),
          damage: Incr::new(self.damage),
          bbox: self.bbox.clone(),
          absorb: self.absorb,
          push: self.push,
        },
        xp: self.value,
        spin_speed: rng.random_range(self.min_speed..self.max_speed),
        angle: Angle::random(&mut rng),
        drift_angle: Angle::random(&mut rng),
      },
      modules: self.modules.iter().map(|m| m()).collect(),
    }
  }
}

pub trait ShapeFactory {
  const MODEL: ShapeModel;

  fn spawn() -> Shape {
    Self::MODEL.create()
  }
}
