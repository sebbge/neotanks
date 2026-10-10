use bytes::Bytes;
use std::sync::{Arc, atomic::AtomicU32};
use tokio::sync::mpsc::Sender;

mod registry;
pub(super) use registry::{PlayerRegistry, Sent};

mod camera;
mod session;
pub(super) use session::Session;

pub type IdSource = Arc<AtomicU32>;

type PlayerTx = Sender<Bytes>;
pub struct Player {
  pub id: u32,
  pub out: PlayerTx,
}
