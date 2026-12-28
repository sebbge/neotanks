use super::BotCommand;
use super::player::Player;
use engine::world::{Tweak, WorldCommand};

pub enum ClientInputCommand {
  Connect { player: Player },
  Disconnect { id: u32 },
  World(WorldCommand),
  Bots(BotCommand),
}

pub enum ServerInputCommand {
  SummonBots { count: u32 },
  SetBots { target: u32 },
  Set { id: u32, tweak: Tweak },
}
