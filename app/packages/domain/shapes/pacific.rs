use super::*;
// ============================ //

pub struct Square;
impl ShapeFactory for Square {
  const MODEL: ShapeModel = ShapeModel {
    name: "Square",
    bbox: RPoly::square(45.0), //? 55 size
    color: ShapeColor::Yellow as u32,
    max_health: 10.0,
    damage: 2.0,
    value: 10,
    absorb: 1.0,
    push: 8.0,
    min_speed: -0.5,
    max_speed: 0.5,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}

pub struct Triangle;
impl ShapeFactory for Triangle {
  const MODEL: ShapeModel = ShapeModel {
    name: "Triangle",
    bbox: RPoly::triangle(55.0),
    color: ShapeColor::Red as u32,
    max_health: 30.0,
    damage: 2.0,
    value: 25,
    absorb: 1.0,
    push: 8.0,
    min_speed: -0.3,
    max_speed: 0.3,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}

pub struct Pentagon;
impl ShapeFactory for Pentagon {
  const MODEL: ShapeModel = ShapeModel {
    name: "Pentagon",
    bbox: RPoly::pentagon(75.0),
    color: ShapeColor::Blue as u32,
    max_health: 100.0,
    damage: 3.0,
    absorb: 0.5,
    push: 11.0,
    value: 130,
    min_speed: -0.2,
    max_speed: 0.2,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}

pub struct Hexagon;
impl ShapeFactory for Hexagon {
  const MODEL: ShapeModel = ShapeModel {
    name: "Hexagon",
    bbox: RPoly::hexagon(84.0),
    color: ShapeColor::Purple as u32,
    max_health: 3000.0,
    damage: 5.0,
    value: 1500,
    absorb: 0.05,
    push: 11.0,
    min_speed: -0.2,
    max_speed: 0.2,

    modules: &[mod_!(Drift), mod_!(BasicDamage)],
  };

  type Params = Vec2;
  fn spawn(pos: Self::Params) -> Shape {
    Self::MODEL.create(pos)
  }
}
