use controller::Rate;

mod commands;
mod core;

#[tokio::main]
async fn main() -> std::io::Result<()> {
  let server = core::Server::new();

  // games
  use controller::EVOLVE_TREE;
  use controller::world::spawn_shape;
  let world = controller::world::FreeForAll::new(EVOLVE_TREE, spawn_shape);
  server.create_game("ffa", world, Rate::normal());

  let world2 = controller::world::FreeForAll::new(EVOLVE_TREE, spawn_shape);
  server.create_game("t2", world2, Rate::normal());

  // console
  let mut console = console::Console::default();
  commands::register(&mut console, &server);
  console.start();

  server.run(3001).await
}
