use super::*;

pub fn setlvl(s: Server) -> Command {
  Command::new("setlvl", "setlvl @<cid> <level>", "Set a player's level and xp", move |args| {
    let (Some(&target), Some(&lvl)) = (args.first(), args.get(1)) else {
      return Err(CommandError::Usage);
    };
    let Target::Client(cid) = Target::parse(target)? else {
      return Err("Invalid client id.".into());
    };
    let max = controller::MAX_LEVEL;
    let level =
      lvl.parse::<u8>().ok().filter(|l| (1..=max).contains(l)).ok_or(format!("Invalid level '{lvl}'. Use: 1-{max}"))?;
    let c = s.clients.get(&cid).ok_or(format!("@{cid} not found."))?;
    let game = c.game.clone().ok_or(format!("@{cid} is not in a game."))?;
    tokio::spawn(async move {
      game.op(ServerInputCommand::SetLevel { id: cid, level }).await;
    });
    Ok(format!("@{cid} set to level {level}."))
  })
}
