use bytes::Bytes;
use tokio::sync::mpsc::Sender;

mod registry;
pub(super) use registry::{PlayerRegistry, Sent};

mod camera;
mod session;
pub(super) use session::Session;

type PlayerTx = Sender<Bytes>;
pub struct Player {
  pub id: u32,
  pub out: PlayerTx,
}
