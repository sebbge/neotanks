use super::*;
// ============================ //

pub struct Crasher;
impl ShapeFactory for Crasher {
  const MODEL: ShapeModel = ShapeModel {
    name: "Crasher",
    bbox: RPoly::triangle(35.0),
    color: ShapeColor::Crasher as u32,
    max_health: 10.0,
    damage: 2.0,
    value: 15,
    absorb: 2.0,
    push: 8.0,
    min_speed: -0.3,
    max_speed: 0.3,

    modules: &[mod_!(Chase { speed: 1.0, accel: 2.6, range: 2000.0 }), mod_!(BasicDamage)],
  };
}

pub struct BigCrasher;
impl ShapeFactory for BigCrasher {
  const MODEL: ShapeModel = ShapeModel {
    name: "Crasher",
    bbox: RPoly::triangle(55.0),
    color: ShapeColor::Crasher as u32,
    max_health: 30.0,
    damage: 2.0,
    value: 25,
    absorb: 0.1,
    push: 12.0,
    min_speed: -0.3,
    max_speed: 0.3,

    modules: &[mod_!(Chase { speed: 1.0, accel: 2.64, range: 2000.0 }), mod_!(BasicDamage)],
  };
}
