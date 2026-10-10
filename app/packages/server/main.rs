use controller::Rate;

mod commands;
mod core;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let server = core::Server::new();

  // games
  use controller::EVOLVE_TREE;
  use controller::world::spawn_shape;
  let world = controller::world::FreeForAll::new(EVOLVE_TREE, spawn_shape);
  server.create_game("ffa", world, Rate::normal());

  let world2 = controller::world::FreeForAll::new(EVOLVE_TREE, spawn_shape);
  server.create_game("t2", world2, Rate::normal());

  // console
  let mut console = console::Console::new();
  let s = server.clone();

  console.register(commands::ping(s.clone())); // ping <gid> | @<cid>
  console.register(commands::list(s.clone())); // list <games|clients>
  console.register(commands::info(s.clone())); // info <gid> | @<cid>
  console.register(commands::summon(s.clone())); // summon <gid> <bot|boss|shape> [count]
  console.register(commands::setlvl(s.clone())); // setlvl @<cid> <level>
  console.register(commands::stop(s.clone())); // stop
  //

  console.start();
  server.run(3001).await;
  return Ok(());
}
