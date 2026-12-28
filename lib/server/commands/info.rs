use super::*;

pub fn info(s: Server) -> Command {
  Command::new("info", "info <gid> | @<cid>", "Detailed info about a game or client", move |args| {
    let &target = args.first().ok_or(CommandError::Usage)?;
    Ok(match Target::parse(target)? {
      Target::Client(cid) => {
        let c = s.clients.get(&cid).ok_or(format!("@{cid} not found."))?;
        format!("Client @{}\nGame:  {}", c.id, c.game_id())
      }
      Target::Game(gid) => {
        let game = s.games.get(gid).ok_or(format!("Game '{gid}' not found."))?;
        let mut text = format!("Game:    {}\nTPS:     {}\nPlayers: {}", game.id, game.tps(), game.player_count());
        let ids = game.player_ids();
        if !ids.is_empty() {
          let ids: Vec<String> = ids.iter().map(|id| format!("@{id}")).collect();
          text += &format!("\nIDs:     {}", ids.join(", "));
        }
        text
      }
    })
  })
}
