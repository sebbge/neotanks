use super::*;

pub fn summon(s: Server) -> Command {
  Command::new(
    "summon",
    "summon <gid> <bot|boss|shape> [count]",
    "Summon one or more entities into a game",
    move |args| {
      let (Some(&gid), Some(&kind)) = (args.first(), args.get(1)) else {
        return Err(CommandError::Usage);
      };
      let count = match args.get(2) {
        Some(n) => n.parse::<u32>().ok().filter(|&n| n > 0).ok_or(format!("Invalid count '{n}'."))?,
        None => 1,
      };
      match kind {
        "bot" => {
          let game = s.games.get(gid).map(|g| g.clone()).ok_or(format!("Game '{gid}' not found."))?;
          let ids: Vec<u32> = (0..count).map(|_| s.client_id()).collect();
          tokio::spawn(async move {
            for id in ids {
              game.op(ServerInputCommand::SummonBot { id }).await;
            }
          });
          Ok(format!("{count} bot(s) summoned into '{gid}'."))
        }
        "boss" => Err("Unimplemented.".into()),
        "shape" => Err("Unimplemented.".into()),
        _ => Err(format!("Unknown kind '{kind}'. Use: bot | boss | shape").into()),
      }
    },
  )
}
