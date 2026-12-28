use controller::Rate;

mod commands;
mod core;

#[tokio::main]
async fn main() -> std::io::Result<()> {
  let server = core::Server::new();

  // games
  use controller::{World, modes};
  server.create_game("ffa", World::new(&modes::FFA), Rate::normal());
  server.create_game("t2", World::new(&modes::TEAMS2), Rate::normal());
  server.create_game("t4", World::new(&modes::TEAMS4), Rate::normal());
  server.create_game("dom", World::new(&modes::DOMINATION), Rate::normal());

  // console
  let mut console = console::Console::default();
  commands::register(&mut console, &server);
  console.start();

  server.run(3001).await
}
