use super::*;

pub fn ping(s: Server) -> Command {
  Command::new("ping", "ping <gid> | @<cid>", "Ping a game or client", move |args| {
    let &target = args.first().ok_or(CommandError::Usage)?;
    let up = format!("{}●{}", Style::GREEN, Style::RESET);
    let down = format!("{}●{}", Style::RED, Style::RESET);
    Ok(match Target::parse(target)? {
      Target::Client(cid) => match s.clients.get(&cid) {
        Some(c) => format!("{up} @{} connected | game: {}", c.id, c.game_id()),
        None => format!("{down} @{cid} not found."),
      },
      Target::Game(gid) => match s.games.get(gid) {
        Some(game) => format!("{up} [{}] {} tps | {} players", game.id, game.tps(), game.player_count()),
        None => format!("{down} Game '{gid}' not found."),
      },
    })
  })
}
