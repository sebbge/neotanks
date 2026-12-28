use super::*;

pub fn bots(s: Server) -> Command {
  Command::new("bots", "bots <gid> <n>", "Keep the game populated up to n tanks with bots", move |args| {
    let (Some(&gid), Some(&n)) = (args.first(), args.get(1)) else {
      return Err(CommandError::Usage);
    };
    let target = n.parse::<u32>().map_err(|_| format!("Invalid count '{n}'."))?;
    let game = s.games.get(gid).map(|g| g.clone()).ok_or(format!("Game '{gid}' not found."))?;
    tokio::spawn(async move {
      game.op(ServerInputCommand::SetBots { target }).await;
    });
    Ok(format!("'{gid}' will be kept at {target} tank(s)."))
  })
}
