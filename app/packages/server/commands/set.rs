use super::*;

pub fn set(s: Server) -> Command {
  Command::new(
    "set",
    "set @<cid> <level|xp|tank|hp|team> <value>",
    "Set a player's level, xp, tank (name or mid), health or team (none to leave)",
    move |args| {
      let (Some(&target), Some(&field), Some(&value)) = (args.first(), args.get(1), args.get(2)) else {
        return Err(CommandError::Usage);
      };
      let Target::Client(cid) = Target::parse(target)? else {
        return Err("Invalid client id.".into());
      };
      let c = s.clients.get(&cid).ok_or(format!("@{cid} not found."))?;
      let game = c.game.clone().ok_or(format!("@{cid} is not in a game."))?;
      let tweak = match field {
        "level" => value.parse::<u8>().ok().filter(|&l| l >= 1).map(Tweak::Level),
        "xp" => value.parse::<u32>().ok().map(Tweak::Xp),
        "hp" => value.parse::<f32>().ok().filter(|h| h.is_finite()).map(Tweak::Health),
        "team" if value == "none" => Some(Tweak::Team(None)),
        "team" => value.parse::<u8>().ok().map(|t| Tweak::Team(Some(t))),
        "tank" => {
          let mid =
            value.parse::<u16>().ok().filter(|&m| game.tree.name(m).is_some()).or_else(|| game.tree.find(value));
          Some(Tweak::Tank(mid.ok_or(format!("Unknown tank '{value}'."))?))
        }
        _ => return Err(format!("Unknown field '{field}'. Use: level | xp | tank | hp | team").into()),
      };
      let tweak = tweak.ok_or(format!("Invalid {field} '{value}'."))?;
      let shown = match &tweak {
        Tweak::Tank(mid) => format!("{} ({mid})", game.tree.name(*mid).unwrap_or("?")),
        _ => value.to_string(),
      };
      tokio::spawn(async move {
        game.op(ServerInputCommand::Set { id: cid, tweak }).await;
      });
      Ok(format!("@{cid} {field} set to {shown}."))
    },
  )
}
