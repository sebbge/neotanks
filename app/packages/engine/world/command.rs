use crate::entity::{Shape, Tank};
use crate::types::Vec2;

pub enum WorldCommand {
  Add { tank: Box<Tank> },
  Del { id: u32 },
  Stat { id: u32, stat: u8 },
  Evolve { id: u32, mid: u16 },
  SetLevel { id: u32, level: u8 },
  Input { id: u32, mov: Vec2, aim: Vec2, left: bool, right: bool },
  AddShape { shape: Shape },
}
