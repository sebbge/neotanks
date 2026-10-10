use super::*;

pub fn setlvl(s: Server) -> Command {
  Command::new("setlvl", "setlvl @<cid> <level>", "Set a player's level and xp", move |args| {
    let (Some(&target), Some(&lvl)) = (args.first(), args.get(1)) else {
      println!("  Usage: setlvl @<cid> <level>");
      return;
    };
    let Some(Ok(cid)) = target.strip_prefix('@').map(str::parse::<u32>) else {
      println!("  Invalid client id.");
      return;
    };
    let max = controller::MAX_LEVEL;
    let level = match lvl.parse::<u8>() {
      Ok(l) if (1..=max).contains(&l) => l,
      _ => {
        println!("  Invalid level '{lvl}'. Use: 1-{max}");
        return;
      }
    };
    let Some(c) = s.clients.get(&cid) else {
      println!("  @{cid} not found.");
      return;
    };
    let Some(game) = c.game.clone() else {
      println!("  @{cid} is not in a game.");
      return;
    };
    tokio::spawn(async move {
      game.op(Operation::SetLevel { id: cid, level }).await;
    });
    println!("  @{cid} set to level {level}.");
  })
}
