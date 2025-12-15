mod counters;
use counters::*;

mod game;
mod server;

#[tokio::main]
async fn main() {
  server::Server::new().run(3000).await
}
