use engine::types::Id;

use std::collections::HashMap;
use tokio::sync::{RwLock, mpsc::UnboundedSender};

pub(super) type Tx = UnboundedSender<Vec<u8>>;

pub(super) struct ClientRegistry {
  conns: RwLock<HashMap<Id, Tx>>,
  max_connections: u32,
}
impl ClientRegistry {
  pub(super) fn new(max_connections: u32) -> Self {
    Self {
      max_connections,
      conns: RwLock::new(HashMap::new()),
    }
  }

  pub(super) async fn add(&self, tx: Tx) -> Option<Id> {
    if self.is_full().await {
      return None;
    }

    let id = crate::player_id();
    self.conns.write().await.insert(id, tx);
    Some(id)
  }

  pub(super) async fn remove(&self, id: Id) {
    self.conns.write().await.remove(&id);
  }

  pub(super) async fn has(&self, id: Id) -> bool {
    self.conns.read().await.contains_key(&id)
  }

  pub(super) async fn broadcast(&self, msg: Vec<u8>) {
    for tx in self.conns.read().await.values() {
      let _ = tx.send(msg.to_vec());
    }
  }

  pub(super) async fn broadcast_except(&self, except_id: Id, msg: Vec<u8>) {
    for (id, tx) in self.conns.read().await.iter() {
      if *id != except_id {
        let _ = tx.send(msg.to_vec());
      }
    }
  }

  pub(super) async fn send_to(&self, id: Id, msg: Vec<u8>) {
    if let Some(tx) = self.conns.read().await.get(&id) {
      let _ = tx.send(msg.to_vec());
    }
  }

  pub(super) async fn count(&self) -> u32 {
    self.conns.read().await.len() as u32
  }

  pub(super) async fn is_full(&self) -> bool {
    self.count().await >= self.max_connections
  }

  pub(super) async fn get_player_ids(&self) -> Vec<Id> {
    self.conns.read().await.keys().cloned().collect()
  }
}
