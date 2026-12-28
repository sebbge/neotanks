use super::BotCommand;
use super::player::Player;
use engine::world::{Tweak, WorldCommand};
use tokio::sync::oneshot;

pub enum ClientInputCommand {
  Connect { player: Player },
  Disconnect { id: u32, done: oneshot::Sender<()> },
  World(WorldCommand),
  Bots(BotCommand),
}

pub enum ServerInputCommand {
  SummonBots { count: u32 },
  SetBots { target: u32 },
  Set { id: u32, tweak: Tweak },
}
