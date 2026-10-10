use axum::extract::ws::{Message, WebSocket};
use bytes::Bytes;
use futures::{SinkExt, StreamExt};
use tokio::sync::mpsc;

use super::Server;
use controller::{ClientMessage, GameHandle};

type ClientOutTx = mpsc::Sender<Bytes>;

#[derive(Clone)]
pub struct Client {
  pub id: u32,
  pub game: Option<GameHandle>,
  wsout_tx: ClientOutTx,
}
impl Client {
  pub(super) const MAX_MESSAGE_SIZE: usize = 1024;
  const OUT_QUEUE: usize = 8;

  pub(super) async fn dispatch(socket: WebSocket, gid: Option<String>, server: Server) {
    let id = server.client_id();

    let (mut wsout, mut wsin) = socket.split();
    let (wsout_tx, mut wsout_rx) = mpsc::channel::<Bytes>(Self::OUT_QUEUE);

    let game = server.games.get(&gid.unwrap_or_default()).map(|g| g.clone());

    let mut client = Client { id, game, wsout_tx };
    server.connect(&client);

    if let Some(game) = &client.game {
      game.connect(&client).await;
    }

    let out_task = tokio::spawn(async move {
      while let Some(data) = wsout_rx.recv().await {
        if wsout.send(Message::Binary(data)).await.is_err() {
          break;
        }
      }
    });

    tokio::spawn(async move {
      while let Some(Ok(msg)) = wsin.next().await {
        match msg {
          Message::Binary(data) => {
            if let Some(ClientMessage::Lobby { gid }) = ClientMessage::decode(&data) {
              let game = server.games.get(&gid).map(|g| g.clone());
              client.set_game(game).await;
              if let Some(mut stored) = server.clients.get_mut(&client.id) {
                stored.game = client.game.clone();
              }
            } else if let Some(game) = &client.game {
              game.handle(client.id, &data).await;
            }
          }
          Message::Close(_) => break,
          _ => {}
        }
      }

      out_task.abort();
      server.disconnect(client.id).await;
    });
  }

  pub fn game_id(&self) -> &str {
    self.game.as_ref().map_or("-", |g| g.id.as_str())
  }

  async fn set_game(&mut self, new_game: Option<GameHandle>) {
    if let Some(game) = &self.game {
      game.disconnect(self.id).await;
    }

    self.game = new_game;

    if let Some(new_game) = &self.game {
      new_game.connect(&self.clone()).await;
    }
  }
}

impl From<&Client> for controller::Player {
  fn from(client: &Client) -> controller::Player {
    controller::Player { id: client.id, out: client.wsout_tx.clone() }
  }
}
