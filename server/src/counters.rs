use std::sync::atomic::{AtomicU32, Ordering};

static NEXT_PLAYER_ID: AtomicU32 = AtomicU32::new(1);
pub fn player_id() -> u32 {
  NEXT_PLAYER_ID.fetch_add(1, Ordering::Relaxed)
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
