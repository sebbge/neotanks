use super::player::{Player, PlayerRegistry};
use super::{BotCommand, ClientInputCommand, ClockHandle, Game, ServerInputCommand};
use crate::protocol::ClientMessage;
use crate::protocol::output::{Message, Pong};
use engine::meta::rules::tree::EvolveTree;
use engine::types::Vec2;
use engine::world::WorldCommand;

use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};

pub type GameTx = mpsc::Sender<ClientInputCommand>;

#[derive(Clone)]
pub struct GameHandle {
  pub id: String,
  tx: GameTx,
  players: Arc<PlayerRegistry>,
  clock: ClockHandle,
  pub tree: &'static EvolveTree,
}
impl GameHandle {
  pub(super) fn new(game: &Game, tx: GameTx) -> Self {
    Self {
      id: game.id.clone(),
      tx,
      players: game.players.clone(),
      clock: game.clock.handle(),
      tree: game.world.mode().tree,
    }
  }

  pub fn tps(&self) -> u16 {
    self.clock.tps()
  }

  pub fn player_count(&self) -> u32 {
    self.players.count()
  }

  pub fn player_ids(&self) -> Vec<u32> {
    self.players.ids()
  }
}

impl GameHandle {
  pub async fn handle(&self, id: u32, data: &[u8]) {
    let Some(msg) = ClientMessage::decode(data) else { return };
    match msg {
      ClientMessage::Join { name } => {
        let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Join { id, name })).await;
      }
      ClientMessage::Input { mov, left, right, auto, dx, dy } => {
        let aim = Vec2::new(dx as f32, dy as f32);
        let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Input { id, mov, aim, left, right, auto })).await;
      }
      ClientMessage::Upgrade { stat } => {
        let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Stat { id, stat })).await;
      }
      ClientMessage::Evolve { mid } => {
        let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Evolve { id, mid })).await;
      }
      ClientMessage::Ping => {
        let data = Pong { tps: self.clock.tps(), tick: self.clock.tick() }.encode();
        let _ = self.players.send_to(id, data);
      }
      ClientMessage::Lobby { .. } => {}
    }
  }

  pub async fn connect(&self, client: impl Into<Player>) {
    let player = client.into();
    // println!("@{} -> {}", player.id, self.id);
    let _ = self.tx.send(ClientInputCommand::Connect { player }).await;
  }

  pub async fn disconnect(&self, id: u32) {
    let (done, gone) = oneshot::channel();
    let _ = self.tx.send(ClientInputCommand::Disconnect { id, done }).await;
    let _ = gone.await;
  }
}

impl GameHandle {
  pub async fn op(&self, op: ServerInputCommand) {
    match op {
      ServerInputCommand::SummonBots { count } => {
        let _ = self.tx.send(ClientInputCommand::Bots(BotCommand::Summon(count))).await;
      }
      ServerInputCommand::SetBots { target } => {
        let _ = self.tx.send(ClientInputCommand::Bots(BotCommand::Target(target))).await;
      }
      ServerInputCommand::Set { id, tweak } => {
        let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Set { id, tweak })).await;
      }
    }
  }
}
