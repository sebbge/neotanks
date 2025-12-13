mod game;
mod server;

use std::sync::atomic::{AtomicU32, Ordering};

use crate::server::Server;

pub const WORLD_SIZE: f32 = 2000.0;
pub const BASE_RADIUS: f32 = 24.0;

static NEXT_TANK_ID: AtomicU32 = AtomicU32::new(1);
pub fn tank_id() -> u32 {
  NEXT_TANK_ID.fetch_add(1, Ordering::Relaxed)
}

static NEXT_BULLET_ID: AtomicU32 = AtomicU32::new(1);
pub fn bullet_id() -> u32 {
  NEXT_BULLET_ID.fetch_add(1, Ordering::Relaxed)
}

static NEXT_SHAPE_ID: AtomicU32 = AtomicU32::new(1);
pub fn shape_id() -> u32 {
  NEXT_SHAPE_ID.fetch_add(1, Ordering::Relaxed)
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
