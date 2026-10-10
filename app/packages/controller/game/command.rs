use super::player::Player;
use engine::world::WorldCommand;

pub enum ClientInputCommand {
  Connect { player: Player },
  Disconnect { id: u32 },
  World(WorldCommand),
}

pub enum ServerInputCommand {
  SummonBot { id: u32 },
  SetLevel { id: u32, level: u8 },
}
