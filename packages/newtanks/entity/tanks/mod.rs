#![allow(unused)]

mod behaviors;

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum TankColor {
  Red = 0xF45B5D,
  Green = 0x63D471,
  Blue = 0x5F79F2,
  Yellow = 0xFFD93D,
  Purple = 0xA56CF2,
}

pub enum TankFov {
  Nearest,
  Near,
  Mid,
  Far,
  Furthest,
}
impl TankFov {
  pub const fn scale(&self) -> f32 {
    match self {
      Self::Nearest => 1.1,
      Self::Near => 1.0,
      Self::Mid => 0.9,
      Self::Far => 0.8,
      Self::Furthest => 0.7,
    }
  }
  pub fn multiplier(&self) -> f32 {
    match self {
      Self::Nearest => 1.2,
      Self::Near => 1.0,
      Self::Mid => 0.8,
      Self::Far => 0.6,
      Self::Furthest => 0.4,
    }
  }
}

mod ac;
pub use ac::ArenaCloser;
mod basic;
pub use basic::Basic;

use crate::protocol::{CannonRenderDef, RenderDefs, TankRenderDef};
use engine::{entity::tank::Tank, types::Vec2};
pub fn render_defs() -> RenderDefs {
  use engine::entity::tank::TankFactory;

  let protos: Vec<(u8, &'static str, Tank)> = vec![
    (1, "basic", Basic::new((0, Vec2::ZERO, String::new())).0),
    (2, "arenacloser", ArenaCloser::new((0, Vec2::ZERO, String::new())).0),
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
          barrel_length_factor: c.mount.barrel_length_f,
          barrel_width_factor: c.mount.barrel_width_f,
          retract_factor: c.retract_f,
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
