use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use tokio::sync::mpsc;

use super::Server;
use controller::GameHandle;

type ClientOutTx = mpsc::Sender<Vec<u8>>;

#[derive(Clone)]
pub struct Client {
  pub id: u32,
  pub name: String,
  pub game: Option<GameHandle>,
  wsout_tx: ClientOutTx,
}
impl Client {
  pub(super) async fn dispatch(socket: WebSocket, gid: Option<String>, server: Server) {
    let id = server.client_id();
    let name = String::new();

    let (mut wsout, mut wsin) = socket.split();
    let (wsout_tx, mut wsout_rx) = mpsc::channel::<Vec<u8>>(64); // Arc<Vec<u8>>

    let game = server.games.get(&gid.unwrap_or_default()).map(|g| g.clone());

    let mut client = Client { id, name, game, wsout_tx };
    server.connect(&client);

    if let Some(game) = &client.game {
      game.connect(&client).await;
    }

    let out_task = tokio::spawn(async move {
      while let Some(data) = wsout_rx.recv().await {
        if wsout.send(Message::Binary(data.into())).await.is_err() {
          break;
        }
      }
    });

    tokio::spawn(async move {
      while let Some(Ok(msg)) = wsin.next().await {
        match msg {
          Message::Binary(data) => {
            if let Some(game) = &client.game {
              game.handle(client.id, &data).await;
            }
          }
          Message::Text(gid) => {
            let game = server.games.get(&gid.to_string()).map(|g| g.clone());
            client.set_game(game).await;
            if let Some(mut stored) = server.clients.get_mut(&client.id) {
              stored.game = client.game.clone();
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
    controller::Player { id: client.id, out: client.wsout_tx.clone(), name: client.name.clone() }
  }
}
