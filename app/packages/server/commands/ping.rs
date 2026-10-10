use super::*;

pub fn ping(s: Server) -> Command {
  Command::new("ping", "ping <gid> | @<cid>", "Ping a game or client", move |args| {
    let Some(&target) = args.first() else {
      println!("  Usage: ping <gid> | @<cid>");
      return;
    };
    if let Some(cid_str) = target.strip_prefix('@') {
      let Ok(cid) = cid_str.parse::<u32>() else {
        println!("  Invalid client id.");
        return;
      };
      if let Some(c) = s.clients.get(&cid) {
        let game = c.game.as_ref().map(|g| g.id.as_str()).unwrap_or("-");
        println!("  \x1b[32m●\x1b[0m @{} connected | {} | game: {}", c.id, c.name, game);
      } else {
        println!("  \x1b[31m●\x1b[0m @{cid} not found.");
      }
    } else if let Some(game) = s.games.get(target) {
      println!("  \x1b[32m●\x1b[0m [{}] {} tps | {} players", game.id, game.tps(), game.player_count());
    } else {
      println!("  \x1b[31m●\x1b[0m Game '{target}' not found.");
    }
  })
}
