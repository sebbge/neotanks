use super::player::{Player, PlayerRegistry};
use super::{ClientInputCommand, ClockHandle, Game, ServerInputCommand};
use crate::protocol::ClientMessage;
use crate::protocol::output::{Message, Pong};
use engine::types::Vec2;
use engine::world::{World, WorldCommand};

use std::sync::Arc;
use tokio::sync::mpsc;

pub type GameTx = mpsc::Sender<ClientInputCommand>;

#[derive(Clone)]
pub struct GameHandle {
  pub id: String,
  tx: GameTx,
  players: Arc<PlayerRegistry>,
  clock: ClockHandle,
}
impl GameHandle {
  pub(super) fn new<T: World>(game: &Game<T>, tx: GameTx) -> Self {
    Self { id: game.id.clone(), tx, players: game.players.clone(), clock: game.clock.handle() }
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
        if let Some(tank) = domain::entity::evolve_tree::EVOLVE_TREE.spawn(id, 0, Vec2::ZERO, name) {
          let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Add { tank: Box::new(tank) })).await;
        }
      }
      ClientMessage::Input { x, y, left, right, dx, dy } => {
        let mov = Vec2::new(x, y);
        let aim = Vec2::new(dx as f32, dy as f32);
        let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Input { id, mov, aim, left, right })).await;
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
    let _ = self.tx.send(ClientInputCommand::Disconnect { id }).await;
  }
}

impl GameHandle {
  pub async fn op(&self, op: ServerInputCommand) {
    match op {
      ServerInputCommand::SummonBot { id } => {
        if let Some(mut bot) = domain::entity::evolve_tree::EVOLVE_TREE.spawn(id, 0, Vec2::ZERO, String::from("Bot")) {
          bot.prepend_module(|| Box::new(domain::entity::tanks::mods::BotAI::default()));
          let _ = self.tx.send(ClientInputCommand::World(WorldCommand::Add { tank: Box::new(bot) })).await;
        }
      }
      ServerInputCommand::SetLevel { id, level } => {
        let _ = self.tx.send(ClientInputCommand::World(WorldCommand::SetLevel { id, level })).await;
      }
    }
  }
}
