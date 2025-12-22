mod core;

#[tokio::main]
async fn main() {
  let server = core::Server::new();
  server.create_lobby("main").await;

  server.run(3001).await;
}
