use super::*;

pub fn list(s: Server) -> Command {
  Command::new("list", "list <games|clients>", "List games or clients", move |args| match args.first().copied() {
    Some("games") => {
      if s.games.is_empty() {
        println!("  No games.");
        return;
      }
      for entry in s.games.iter() {
        println!("  [{}] {} tps | {} players", entry.id, entry.tps(), entry.player_count());
      }
    }
    Some("clients") => {
      if s.clients.is_empty() {
        println!("  No clients.");
        return;
      }
      for entry in s.clients.iter() {
        let game = entry.game.as_ref().map(|g| g.id.as_str()).unwrap_or("-");
        println!("  @{} | {} | game: {}", entry.id, entry.name, game);
      }
    }
    _ => println!("  Usage: list <games|clients>"),
  })
}
