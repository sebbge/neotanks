use std::collections::HashMap;
use tokio::io::AsyncBufReadExt;

pub struct Style;
impl Style {
  pub const BOLD: &str = "\x1b[1m";
  pub const GRAY: &str = "\x1b[90m";
  pub const RED: &str = "\x1b[31m";
  pub const GREEN: &str = "\x1b[32m";
  pub const YELLOW: &str = "\x1b[33m";
  pub const CYAN: &str = "\x1b[36m";
  pub const RESET: &str = "\x1b[0m";
}

pub enum CommandError {
  Usage,
  Msg(String),
}
impl From<&str> for CommandError {
  fn from(msg: &str) -> Self {
    Self::Msg(msg.to_string())
  }
}
impl From<String> for CommandError {
  fn from(msg: String) -> Self {
    Self::Msg(msg)
  }
}

pub type Reply = Result<String, CommandError>;
type Handler = Box<dyn Fn(&[&str]) -> Reply + Send + Sync>;

pub struct Command {
  name: String,
  description: String,
  usage: String,
  handler: Handler,
}
impl Command {
  pub fn new(
    name: impl Into<String>,
    usage: impl Into<String>,
    description: impl Into<String>,
    handler: impl Fn(&[&str]) -> Reply + Send + Sync + 'static,
  ) -> Self {
    Self { name: name.into(), usage: usage.into(), description: description.into(), handler: Box::new(handler) }
  }

  fn run(&self, args: &[&str]) {
    match (self.handler)(args) {
      Ok(text) => text.lines().for_each(|line| println!("  {line}")),
      Err(CommandError::Usage) => println!("  Usage: {}", self.usage),
      Err(CommandError::Msg(msg)) => println!("  {msg}"),
    }
  }
}

#[derive(Default)]
pub struct Console {
  commands: HashMap<String, Command>,
}
impl Console {
  pub fn register(&mut self, cmd: Command) -> &mut Self {
    self.commands.insert(cmd.name.clone(), cmd);
    self
  }

  pub fn start(self) {
    println!("{} Console ready. Type 'help' for commands. {}", Style::GRAY, Style::RESET);

    tokio::spawn(async move {
      let stdin = tokio::io::stdin();
      let reader = tokio::io::BufReader::new(stdin);
      let mut lines = reader.lines();

      loop {
        match lines.next_line().await {
          Ok(Some(line)) => self.dispatch(&line),
          Ok(None) => break,
          Err(e) => {
            eprintln!("[console] read error: {e}");
            break;
          }
        }
      }
    });
  }

  fn dispatch(&self, input: &str) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    let Some((&name, args)) = parts.split_first() else {
      return;
    };

    match name {
      "help" => self.help(args),
      _ => match self.commands.get(name) {
        Some(cmd) => cmd.run(args),
        None => println!("Unknown command: {}{name}{}. Type 'help' for a list.", Style::YELLOW, Style::RESET),
      },
    }
  }

  fn help(&self, args: &[&str]) {
    let Some(&name) = args.first() else {
      println!("{}Commands:{}", Style::BOLD, Style::RESET);
      println!("  {}help [command]{}: Show this help", Style::CYAN, Style::RESET);
      let mut entries: Vec<_> = self.commands.iter().collect();
      entries.sort_by_key(|(k, _)| *k);
      for (_, cmd) in entries {
        println!("  {}{}{}: {}", Style::CYAN, cmd.usage, Style::RESET, cmd.description);
      }
      return;
    };
    if name == "help" {
      println!("  help [command]: Show help for a command or list all.");
      return;
    }
    match self.commands.get(name) {
      Some(cmd) => println!("  {}{}{}: {}", Style::CYAN, cmd.usage, Style::RESET, cmd.description),
      None => println!("Unknown command: {}{name}{}", Style::YELLOW, Style::RESET),
    }
  }
}
