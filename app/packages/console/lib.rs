use std::collections::HashMap;
use tokio::io::AsyncBufReadExt;

type Handler = Box<dyn Fn(&[&str]) + Send + Sync>;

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
    handler: impl Fn(&[&str]) + Send + Sync + 'static,
  ) -> Self {
    Self { name: name.into(), usage: usage.into(), description: description.into(), handler: Box::new(handler) }
  }
}

pub struct Console {
  commands: HashMap<String, Command>,
}

impl Console {
  pub fn new() -> Self {
    Self { commands: HashMap::new() }
  }

  pub fn register(&mut self, cmd: Command) -> &mut Self {
    self.commands.insert(cmd.name.clone(), cmd);
    self
  }

  pub fn start(self) {
    println!("\x1b[90m Console ready. Type 'help' for commands. \x1b[0m");

    tokio::spawn(async move {
      let stdin = tokio::io::stdin();
      let reader = tokio::io::BufReader::new(stdin);
      let mut lines = reader.lines();

      loop {
        match lines.next_line().await {
          Ok(Some(line)) => {
            let trimmed = line.trim().to_string();
            if !trimmed.is_empty() {
              self.dispatch(&trimmed);
            }
          }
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
    if parts.is_empty() {
      return;
    }

    let name = parts[0];
    let args = &parts[1..];

    match name {
      "help" => self.cmd_help(args),
      _ => {
        if let Some(cmd) = self.commands.get(name) {
          (cmd.handler)(args);
        } else {
          println!("Unknown command: \x1b[33m{name}\x1b[0m — type 'help' for a list.");
        }
      }
    }
  }

  fn cmd_help(&self, args: &[&str]) {
    if let Some(&name) = args.first() {
      if name == "help" {
        println!("  help [command] — Show help for a command or list all.");
        return;
      }
      if let Some(cmd) = self.commands.get(name) {
        println!("  \x1b[36m{}\x1b[0m — {}", cmd.usage, cmd.description);
      } else {
        println!("Unknown command: \x1b[33m{name}\x1b[0m");
      }
    } else {
      println!("\x1b[1mCommands:\x1b[0m");
      println!("  \x1b[36mhelp [command]\x1b[0m — Show this help");
      let mut entries: Vec<_> = self.commands.iter().collect();
      entries.sort_by_key(|(k, _)| *k);
      for (_, cmd) in entries {
        println!("  \x1b[36m{}\x1b[0m — {}", cmd.usage, cmd.description);
      }
    }
  }
}
impl Default for Console {
  fn default() -> Self {
    Self::new()
  }
}
