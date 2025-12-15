use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::response::Response;
use futures::{SinkExt, StreamExt};
use tokio::sync::mpsc;

use crate::game::{Game, Vec2};
use crate::server::{ClientMessage, Protocol, Server, ServerMessage};

pub async fn ws_handler_auto(ws: WebSocketUpgrade, State(server): State<Arc<Server>>) -> Response {
  let game = server.find_available().await;
  ws.on_upgrade(move |socket| handle_socket(socket, game))
}

pub async fn ws_handler_lobby(
  Path(id): Path<String>,
  State(server): State<Arc<Server>>,
  ws: WebSocketUpgrade,
) -> Response {
  let game = server.get_or_create(&format!("lobby-{}", id)).await;
  ws.on_upgrade(move |socket| handle_socket(socket, game))
}

pub async fn ws_handler_room(
  Path(id): Path<String>,
  State(server): State<Arc<Server>>,
  ws: WebSocketUpgrade,
) -> Response {
  let game = server.get_or_create(&format!("room-{}", id)).await;
  ws.on_upgrade(move |socket| handle_socket(socket, game))
}

async fn handle_socket(socket: WebSocket, state: Arc<Game>) {
  let (mut sender, mut receiver) = socket.split();

  // outgoing channel
  let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();

  // forward messages from channel to websocket
  let send_task = tokio::spawn(async move {
    while let Some(data) = rx.recv().await {
      if sender.send(Message::Binary(data.into())).await.is_err() {
        break;
      }
    }
  });

  let mut player_id: Option<u32> = None;

  // handle incoming messages
  while let Some(msg) = receiver.next().await {
    let msg = match msg {
      Ok(m) => m,
      Err(_) => break,
    };

    match msg {
      Message::Binary(data) => {
        if let Ok(client_msg) = Protocol::decode(&data) {
          match client_msg {
            ClientMessage::Join { name } => {
              if let Some(old_id) = player_id {
                state.remove_player(old_id).await;
              }

              let id = state.add_player(name, tx.clone()).await;
              player_id = Some(id);

              let welcome = ServerMessage::Welcome {
                player_id: id,
                world_size: state.get_world_size().await, //TODO: depends on gamemode/lobby (defs)
              };
              state.send_to(id, &welcome).await;

              println!("Player {} joined", id);
            }

            ClientMessage::Input {
              move_x,
              move_y,
              target_angle,
              shooting,
            } => {
              if let Some(id) = player_id {
                let new_pos = Vec2::new(move_x, move_y);
                state.update_player_input(id, new_pos, target_angle, shooting).await;
              }
            }

            ClientMessage::Upgrade { stat_index } => {
              if let Some(id) = player_id {
                state.upgrade_stat(id, stat_index).await;
              }
            }

            ClientMessage::Ping { timestamp } => {
              if let Some(id) = player_id {
                let pong = ServerMessage::Pong { timestamp };
                state.send_to(id, &pong).await;
              }
            }
          }
        }
      }

      Message::Close(_) => break,
      _ => {}
    }
  }

  // cleanup
  if let Some(id) = player_id {
    state.remove_player(id).await;
    println!("Player {} disconnected", id);
  }

  send_task.abort();
}
