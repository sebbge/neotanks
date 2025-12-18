use crate::Id;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{RwLock, mpsc::UnboundedSender};

pub(super) type Tx = UnboundedSender<Vec<u8>>;

static NEXT_PLAYER_ID: AtomicU32 = AtomicU32::new(1);

#[derive(Default, Clone)]
pub struct Conn(Arc<RwLock<HashMap<Id, Tx>>>);
impl Conn {
  pub async fn add(&self, tx: Tx) -> Id {
    let id = NEXT_PLAYER_ID.fetch_add(1, Ordering::Relaxed);
    self.0.write().await.insert(id, tx);
    id
  }

  pub async fn remove(&self, id: Id) {
    self.0.write().await.remove(&id);
  }

  pub async fn has(&self, id: Id) -> bool {
    self.0.read().await.contains_key(&id)
  }

  pub async fn broadcast(&self, msg: Vec<u8>) {
    for tx in self.0.read().await.values() {
      let _ = tx.send(msg.to_vec());
    }
  }

  pub async fn broadcast_except(&self, except_id: Id, msg: Vec<u8>) {
    for (id, tx) in self.0.read().await.iter() {
      if *id != except_id {
        let _ = tx.send(msg.to_vec());
      }
    }
  }

  pub async fn send_to(&self, id: Id, msg: Vec<u8>) {
    if let Some(tx) = self.0.read().await.get(&id) {
      let _ = tx.send(msg.to_vec());
    }
  }

  pub async fn count(&self) -> Id {
    self.0.read().await.len() as Id
  }

  pub async fn get_player_ids(&self) -> Vec<Id> {
    self.0.read().await.keys().cloned().collect()
  }
}
