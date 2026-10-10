use super::*;

pub fn info(s: Server) -> Command {
  Command::new("info", "info <gid> | @<cid>", "Detailed info about a game or client", move |args| {
    let Some(&target) = args.first() else {
      println!("  Usage: info <gid> | @<cid>");
      return;
    };
    if let Some(cid_str) = target.strip_prefix('@') {
      let Ok(cid) = cid_str.parse::<u32>() else {
        println!("  Invalid client id.");
        return;
      };
      if let Some(c) = s.clients.get(&cid) {
        let game = c.game.as_ref().map(|g| g.id.as_str()).unwrap_or("-");
        println!("  Client @{}", c.id);
        println!("  Name:  {}", c.name);
        println!("  Game:  {}", game);
      } else {
        println!("  @{cid} not found.");
      }
    } else if let Some(game) = s.games.get(target) {
      let ids = game.player_ids();
      println!("  Game:    {}", game.id);
      println!("  TPS:     {}", game.tps());
      println!("  Players: {}", game.player_count());
      if !ids.is_empty() {
        let id_strs: Vec<String> = ids.iter().map(|id| format!("@{id}")).collect();
        println!("  IDs:     {}", id_strs.join(", "));
      }
    } else {
      println!("  Game '{target}' not found.");
    }
  })
}
