use crate::core::Server;
use console::{Command, CommandError, Console, Style};
use controller::{ServerInputCommand, Tweak};

mod bots;
mod info;
mod list;
mod ping;
mod set;
mod stop;
mod summon;

pub fn register(console: &mut Console, server: &Server) {
  for command in [ping::ping, list::list, info::info, summon::summon, bots::bots, set::set, stop::stop] {
    console.register(command(server.clone()));
  }
}

enum Target<'a> {
  Game(&'a str),
  Client(u32),
}
impl<'a> Target<'a> {
  fn parse(arg: &'a str) -> Result<Self, CommandError> {
    match arg.strip_prefix('@') {
      Some(cid) => cid.parse().map(Self::Client).map_err(|_| "Invalid client id.".into()),
      None => Ok(Self::Game(arg)),
    }
  }
}
