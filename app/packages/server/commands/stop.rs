use super::*;

pub fn stop(_s: Server) -> Command {
  Command::new("stop", "stop", "Shut down the server", |_| {
    println!("  Shutting down...");
    std::process::exit(0);
  })
}
