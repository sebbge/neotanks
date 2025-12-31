#![allow(unused)]
use engine::{
  entity::{
    base::{BoundingBox, Entity, Increaseable},
    tank::{
      Tank, TankData,
      cannon::{Cannon, Mount},
    },
  },
  types::{InvMass, Vec2},
};

use super::bullet::BasicBullet;
use rand::Rng;

use crate::protocol::{CannonRenderDef, RenderDefs, TankRenderDef};

mod behavior;
mod props;
use props::*;

pub fn new_basic(id: u32, pos: Vec2, name: String) -> Tank {
  let mut rng = rand::rng();

  let base = Entity {
    id,
    pos,
    vel: Vec2::ZERO,
    angle: 0.0,
    mass: InvMass::new(5.0),
    color: [TankColor::Red, TankColor::Green, TankColor::Blue, TankColor::Purple][rng.random_range(0..4)] as u32,
    health: 100.0,
    max_health: Increaseable::new(100.0),
    damage: Increaseable::new(10.0),
    bbox: BoundingBox::circle(24.0),
  };
  let fov = TankFov::Nearest.scale();
  let xp = 0;
  let data = TankData::new(base, name, 1, fov, xp);
  let mut tank = Tank::new(data);
  //

  let mut c1_reload = Increaseable::new(0.6); // 0.6: base tank reload
  c1_reload.stat_increase(0, 1.5);

  let cannon = Cannon::new(
    Mount {
      dir: Vec2::from_angle(0.0),
      dist: 40.0,
      angle_offset: 0.0,
    },
    BasicBullet {
      radius: 12.0, // 12.0: base bullet radius
      speed: 300.0, // 300.0: base bullet speed
      health: 1.0,  // 1.0: base bullet health
      damage: 5.0,  // 5.0: base bullet damage
    },
    c1_reload,
    0.4,
  );
  tank.add_cannon(cannon);
  //

  tank.add_behavior(behavior::BasicMovement(true));
  tank.add_behavior(behavior::BasicDamage);

  tank
}

pub fn new_arenacloser(id: u32, pos: Vec2, name: String) -> Tank {
  let base = Entity {
    id,
    pos,
    vel: Vec2::ZERO,
    angle: 0.0,
    mass: InvMass::new(0.0),
    color: TankColor::Yellow as u32,
    health: 9999.0,
    max_health: Increaseable::new(9999.0),
    damage: Increaseable::new(0.0),
    bbox: BoundingBox::circle(64.0),
  };
  let fov = TankFov::Furthest.scale();
  let xp = 20000;
  let data = TankData::new(base, name, 2, fov, xp);
  let mut tank = Tank::new(data);
  //

  let c1_reload = Increaseable::new(0.4);
  // c1_reload.stat_increase(0, 1.5);
  tank.add_cannon(Cannon::new(
    Mount {
      dir: Vec2::from_angle(0.0),
      dist: 80.0,
      angle_offset: 0.0,
    },
    BasicBullet {
      radius: 32.0,
      speed: 800.0,
      health: 10.0,
      damage: 300.0,
    },
    c1_reload,
    0.1,
  ));
  //

  tank.add_behavior(behavior::BasicMovement(false));
  tank.add_behavior(behavior::Invincible);

  tank
}

pub fn render_defs() -> RenderDefs {
  let protos: Vec<(u8, &'static str, Tank)> = vec![
    (1, "basic", new_basic(0, Vec2::ZERO, String::new())),
    (2, "arenacloser", new_arenacloser(0, Vec2::ZERO, String::new())),
  ];

  let mut tanks = Vec::with_capacity(protos.len());
  for (kind, name, t) in protos {
    let cannons = t
      .cannons()
      .iter()
      .map(|c| {
        let (dir_x, dir_y) = c.mount.dir.split();
        CannonRenderDef {
          dir_x,
          dir_y,
          angle_offset: c.mount.angle_offset,
          dist: c.mount.dist,
          barrel_length_factor: c.barrel_length_factor,
          barrel_width_factor: c.barrel_width_factor,
          retract_factor: c.retract_factor,
        }
      })
      .collect();

    tanks.push(TankRenderDef {
      kind,
      name: name.to_string(),
      cannons,
    });
  }

  RenderDefs { tanks }
}
