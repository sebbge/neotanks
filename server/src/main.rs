mod game;
mod server;

use std::sync::atomic::{AtomicU32, Ordering};

use crate::server::Server;

pub const WORLD_SIZE: f32 = 1000.0;
pub const BASE_RADIUS: f32 = 24.0;

//TODO: shape, tank, bullet. id counters
static NEXT_ID: AtomicU32 = AtomicU32::new(1);
pub fn id() -> u32 {
  NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

static NEXT_LOBBY_ID: AtomicU32 = AtomicU32::new(1);
pub fn lobby_id() -> u32 {
  NEXT_LOBBY_ID.fetch_add(1, Ordering::Relaxed)
}

#[tokio::main]
async fn main() {
  let server = Server::new();
  server.run().await;
}
