use super::*;

pub fn list(s: Server) -> Command {
  Command::new("list", "list <games|clients>", "List games or clients", move |args| match args.first().copied() {
    Some("games") if s.games.is_empty() => Ok("No games.".to_string()),
    Some("games") => {
      let lines: Vec<String> =
        s.games.iter().map(|g| format!("[{}] {} tps | {} players", g.id, g.tps(), g.player_count())).collect();
      Ok(lines.join("\n"))
    }
    Some("clients") if s.clients.is_empty() => Ok("No clients.".to_string()),
    Some("clients") => {
      let lines: Vec<String> = s.clients.iter().map(|c| format!("@{} | game: {}", c.id, c.game_id())).collect();
      Ok(lines.join("\n"))
    }
    _ => Err(CommandError::Usage),
  })
}
