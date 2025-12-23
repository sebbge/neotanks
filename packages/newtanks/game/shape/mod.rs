use engine::{
  entity::{
    BoundingBox, EntityBase,
    shape::{Shape, ShapeColor},
  },
  types::{InvMass, Vec2},
};

use rand::Rng;

pub fn new_square(pos: Vec2) -> Shape {
  let mut rng = rand::rng();

  Shape {
    name: String::from("Square"),
    base: EntityBase {
      id: crate::shape_id(),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      mass: InvMass::new(1.0),
      color: ShapeColor::Yellow as u32,
      health: 8.0,
      max_health: 8.0,
      damage: 8.0,
      bbox: BoundingBox::square(20.0),
    },

    xp: 10,
    spin_speed: rng.random_range(-0.5..0.5),
    drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
    drift_timer: rng.random_range(3.0..8.0),
  }
}

pub fn new_triangle(pos: Vec2) -> Shape {
  let mut rng = rand::rng();

  Shape {
    name: String::from("Triangle"),
    base: EntityBase {
      id: crate::shape_id(),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      mass: InvMass::new(4.0),
      color: ShapeColor::Red as u32,
      health: 24.0,
      max_health: 24.0,
      damage: 12.0,
      bbox: BoundingBox::triangle(24.0),
    },

    xp: 25,
    spin_speed: rng.random_range(-0.3..0.3),
    drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
    drift_timer: rng.random_range(3.0..8.0),
  }
}

pub fn new_pentagon(pos: Vec2) -> Shape {
  let mut rng = rand::rng();

  Shape {
    name: String::from("Pentagon"),
    base: EntityBase {
      id: crate::shape_id(),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      mass: InvMass::new(8.0),
      color: ShapeColor::Blue as u32,
      health: 116.0,
      max_health: 116.0,
      damage: 20.0,
      bbox: BoundingBox::pentagon(40.0),
    },

    xp: 130,
    spin_speed: rng.random_range(-0.2..0.2),
    drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
    drift_timer: rng.random_range(3.0..8.0),
  }
}

pub fn new_hexagon(pos: Vec2) -> Shape {
  let mut rng = rand::rng();

  Shape {
    name: String::from("Hexagon"),
    base: EntityBase {
      id: crate::shape_id(),
      pos,
      vel: Vec2::ZERO,
      angle: rng.random_range(0.0..std::f32::consts::TAU),
      mass: InvMass::new(12.0),
      color: ShapeColor::Purple as u32,
      health: 2200.0,
      max_health: 2200.0,
      damage: 22.0,
      bbox: BoundingBox::hexagon(40.0),
    },

    xp: 1500,
    //
    spin_speed: rng.random_range(-0.2..0.2),
    drift_angle: rng.random_range(0.0..std::f32::consts::TAU),
    drift_timer: rng.random_range(3.0..8.0),
  }
}
