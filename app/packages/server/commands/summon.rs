use super::*;

pub fn summon(s: Server) -> Command {
  Command::new(
    "summon",
    "summon <gid> <bot|boss|shape> [count]",
    "Summon one or more entities into a game",
    move |args| {
      let (Some(&gid), Some(&kind)) = (args.first(), args.get(1)) else {
        println!("  Usage: summon <gid> <bot|boss|shape> [count]");
        return;
      };
      let count = match args.get(2) {
        Some(n) => match n.parse::<u32>() {
          Ok(n) if n > 0 => n,
          _ => {
            println!("  Invalid count '{n}'.");
            return;
          }
        },
        None => 1,
      };
      match kind {
        "bot" => {
          if let Some(game) = s.games.get(gid) {
            let ids: Vec<u32> = (0..count).map(|_| s.client_id()).collect();
            let game = game.clone();
            tokio::spawn(async move {
              for id in ids {
                game.op(Operation::SummonBot { id }).await;
              }
            });
            println!("  {count} bot(s) summoned into '{gid}'.");
          } else {
            println!("  Game '{gid}' not found.");
          }
        }
        "boss" => println!("  Unimplemented."),
        "shape" => println!("  Unimplemented."),
        _ => println!("  Unknown kind '{kind}'. Use: bot | boss | shape"),
      }
    },
  )
}
