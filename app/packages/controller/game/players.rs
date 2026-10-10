use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc::Sender;

pub(super) type PlayerTx = Sender<Vec<u8>>;
pub struct Player {
  pub id: u32,
  pub out: PlayerTx,
  pub name: String,
}

pub(super) struct PlayerRegistry {
  map: DashMap<u32, Player>,
  max_connections: u32,
}
impl PlayerRegistry {
  pub(super) fn new(max_connections: u32) -> Arc<Self> {
    Arc::new(Self { map: DashMap::new(), max_connections })
  }

  pub(super) fn add(&self, new_player: Player) -> bool {
    if self.is_full() {
      return false;
    }

    self.map.insert(new_player.id, new_player);
    true
  }

  pub(super) fn remove(&self, id: u32) -> Option<(u32, Player)> {
    self.map.remove(&id)
  }

  pub(super) fn count(&self) -> u32 {
    self.map.len() as u32
  }

  pub(super) fn is_full(&self) -> bool {
    self.count() >= self.max_connections
  }

  pub(super) fn ids(&self) -> Vec<u32> {
    self.map.iter().map(|player| *player.key()).collect()
  }

  //
  pub(super) fn send_to(&self, id: u32, msg: Vec<u8>) {
    if let Some(player) = self.map.get(&id) {
      let _ = player.out.try_send(msg);
    }
  }
  pub(super) fn broadcast(&self, msg: Vec<u8>) {
    for player in self.map.iter() {
      let _ = player.out.try_send(msg.clone());
    }
  }
}
