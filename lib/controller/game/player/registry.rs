use super::Player;
use bytes::Bytes;
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc::error::TrySendError;

#[derive(PartialEq, Eq)]
pub enum Sent {
  Ok,
  Full,
  Missing,
}

pub struct PlayerRegistry {
  map: DashMap<u32, Player>,
  max_connections: u32,
}
impl PlayerRegistry {
  pub fn new(max_connections: u32) -> Arc<Self> {
    Arc::new(Self { map: DashMap::new(), max_connections })
  }

  pub fn add(&self, new_player: Player) -> bool {
    if self.is_full() {
      return false;
    }

    self.map.insert(new_player.id, new_player);
    true
  }

  pub fn remove(&self, id: u32) -> Option<Player> {
    self.map.remove(&id).map(|(_, player)| player)
  }

  pub fn count(&self) -> u32 {
    self.map.len() as u32
  }

  pub fn is_full(&self) -> bool {
    self.count() >= self.max_connections
  }

  pub fn ids(&self) -> Vec<u32> {
    self.map.iter().map(|player| *player.key()).collect()
  }

  pub fn fill_ids(&self, out: &mut Vec<u32>) {
    out.clear();
    out.extend(self.map.iter().map(|player| *player.key()));
  }

  //
  pub fn can_send(&self, id: u32) -> bool {
    self.map.get(&id).is_some_and(|player| player.out.capacity() > 0)
  }

  pub fn send_to(&self, id: u32, msg: Bytes) -> Sent {
    let Some(player) = self.map.get(&id) else {
      return Sent::Missing;
    };
    match player.out.try_send(msg) {
      Ok(()) => Sent::Ok,
      Err(TrySendError::Full(_)) => Sent::Full,
      Err(TrySendError::Closed(_)) => Sent::Missing,
    }
  }

  pub fn broadcast(&self, msg: &Bytes) {
    for player in self.map.iter() {
      let _ = player.out.try_send(msg.clone());
    }
  }
}
