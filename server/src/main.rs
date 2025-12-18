mod protocol;
mod server;

#[tokio::main]
async fn main() {
  server::Server::new().run(3001).await
}
