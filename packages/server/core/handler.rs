use super::Server;
use newtanks::GameHandle;

use axum::extract::{Path, State, ws};
use axum::response::Response;
use futures::{SinkExt, StreamExt};
use tokio::sync::mpsc;

pub async fn auto(ws: ws::WebSocketUpgrade, State(server): State<Server>) -> Response {
  let game = server.get_lobby("main").await;
  ws.on_upgrade(move |socket| handle(socket, game))
}

pub async fn lobby(Path(id): Path<String>, State(server): State<Server>, ws: ws::WebSocketUpgrade) -> Response {
  let game = server.get_lobby(&id).await;
  ws.on_upgrade(move |socket| handle(socket, game))
}

pub async fn room(Path(id): Path<String>, State(server): State<Server>, ws: ws::WebSocketUpgrade) -> Response {
  let game = server.get_room(&id).await;
  ws.on_upgrade(move |socket| handle(socket, game))
}

async fn handle(mut socket: ws::WebSocket, game: Option<GameHandle>) {
  let Some(game) = game else {
    let msg = newtanks::err_msg("This game does not exist.");
    if let Ok(data) = msg.encode() {
      let _ = socket.send(ws::Message::Binary(data.into())).await;
    }
    let _ = socket.close().await;
    return;
  };

  let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
  if let Some(player_id) = game.connect(tx).await {
    println!("Player {} connected", player_id);
    let (mut sender, mut receiver) = socket.split();

    let send_task = tokio::spawn(async move {
      while let Some(data) = rx.recv().await {
        if sender.send(ws::Message::Binary(data.into())).await.is_err() {
          break;
        }
      }
    });

    while let Some(Ok(msg)) = receiver.next().await {
      match msg {
        ws::Message::Binary(data) => game.handle(player_id, &data).await,
        ws::Message::Close(_) => break,
        _ => {}
      }
    }

    game.disconnect(player_id).await;
    println!("Player {} disconnected", player_id);
    send_task.abort();
  } else {
    let msg = newtanks::err_msg("Server is busy.");
    if let Ok(data) = msg.encode() {
      let _ = socket.send(ws::Message::Binary(data.into())).await;
    }
  }
}
