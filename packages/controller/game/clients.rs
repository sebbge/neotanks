use engine::Ids;
use std::collections::HashMap;
use tokio::sync::{RwLock, mpsc::Sender};

pub(super) type Tx = Sender<Vec<u8>>;

pub(super) struct ClientRegistry {
  ids: Ids,
  conns: RwLock<HashMap<u32, Tx>>,
  max_connections: u32,
}
impl ClientRegistry {
  pub(super) fn new(max_connections: u32, ids: Ids) -> Self {
    Self {
      ids,
      max_connections,
      conns: RwLock::new(HashMap::new()),
    }
  }

  pub(super) async fn add(&self, tx: Tx) -> Option<u32> {
    if self.is_full().await {
      return None;
    }

    let id = self.ids.lock().unwrap().alloc();
    self.conns.write().await.insert(id, tx);
    Some(id)
  }

  pub(super) async fn remove(&self, id: u32) {
    self.conns.write().await.remove(&id);
  }

  pub(super) async fn has(&self, id: u32) -> bool {
    self.conns.read().await.contains_key(&id)
  }

  pub(super) async fn broadcast(&self, msg: Vec<u8>) {
    for tx in self.conns.read().await.values() {
      let _ = tx.try_send(msg.clone());
    }
  }

  pub(super) async fn send_to(&self, id: u32, msg: Vec<u8>) {
    if let Some(tx) = self.conns.read().await.get(&id) {
      let _ = tx.try_send(msg);
    }
  }

  pub(super) async fn count(&self) -> u32 {
    self.conns.read().await.len() as u32
  }

  pub(super) async fn is_full(&self) -> bool {
    self.count().await >= self.max_connections
  }

  pub(super) async fn get_player_ids(&self) -> Vec<u32> {
    self.conns.read().await.keys().cloned().collect()
  }
}
