use super::Server;
use crate::protocol::ClientMessage;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::response::Response;
use futures::{SinkExt, StreamExt};
use game::Game;
use std::sync::Arc;
use tokio::sync::mpsc;

pub async fn auto(ws: WebSocketUpgrade, State(server): State<Arc<Server>>) -> Response {
  let game = server.find_available().await;
  ws.on_upgrade(move |socket| handle(socket, game))
}

pub async fn lobby(Path(id): Path<String>, State(server): State<Arc<Server>>, ws: WebSocketUpgrade) -> Response {
  let game = server.get_or_create(&format!("lobby-{}", id)).await;
  ws.on_upgrade(move |socket| handle(socket, game))
}

pub async fn room(Path(id): Path<String>, State(server): State<Arc<Server>>, ws: WebSocketUpgrade) -> Response {
  let game = server.get_or_create(&format!("room-{}", id)).await;
  ws.on_upgrade(move |socket| handle(socket, game))
}

async fn handle(socket: WebSocket, game: Arc<Game>) {
  let (mut sender, mut receiver) = socket.split();
  let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
  let send_task = tokio::spawn(async move {
    while let Some(data) = rx.recv().await {
      if sender.send(Message::Binary(data.into())).await.is_err() {
        break;
      }
    }
  });

  let player_id = game.connect(tx).await;

  while let Some(msg) = receiver.next().await {
    let msg = match msg {
      Ok(m) => m,
      Err(_) => break,
    };

    match msg {
      Message::Binary(data) => {
        let game = game.clone();
        if let Ok(msg) = ClientMessage::decode(&data) {
          Server::handle(game, player_id, msg).await;
        }
      }
      Message::Close(_) => break,
      _ => {}
    }
  }

  game.remove_player(player_id).await;
  println!("Player {} disconnected", player_id);

  send_task.abort();
}

use crate::protocol::ServerMessage;
use game::GameEvent;

pub async fn on_tick((state, events, conn): game::Tick) {
  let view_radius = 1500.0;
  let view_radius2 = view_radius * view_radius;
  let player_ids = conn.get_player_ids().await;

  let mut player_pos_by_id = std::collections::HashMap::with_capacity(state.tanks.len());
  for t in &state.tanks {
    player_pos_by_id.insert(t.data.id, t.data.pos);
  }

  for player_id in player_ids {
    if let Some(&player_pos) = player_pos_by_id.get(&player_id) {
      let tanks: Vec<_> = state
        .tanks
        .iter()
        .filter(|t| t.data.pos.distance_between_squared(player_pos) < view_radius2)
        .map(Into::into)
        .collect();

      let bullets: Vec<_> = state
        .bullets
        .iter()
        .filter(|b| b.data.pos.distance_between_squared(player_pos) < view_radius2)
        .map(Into::into)
        .collect();

      let shapes: Vec<_> = state
        .shapes
        .iter()
        .filter(|s| s.pos.distance_between_squared(player_pos) < view_radius2)
        .map(Into::into)
        .collect();

      let msg = ServerMessage::WorldState { tanks, bullets, shapes };

      if let Ok(data) = msg.encode() {
        conn.send_to(player_id, data).await;
      }
    }
  }

  for event in events {
    match event {
      GameEvent::PlayerJoined { id, name, x, y } => {
        let msg = ServerMessage::PlayerJoined { id, name, x, y };
        if let Ok(data) = msg.encode() {
          conn.broadcast_except(id, data).await;
        }
      }
      GameEvent::PlayerLeft { id, .. } => {
        let msg = ServerMessage::PlayerLeft { id };
        if let Ok(data) = msg.encode() {
          conn.broadcast(data).await;
        }
      }
      GameEvent::TankKilled {
        killer_id,
        victim_id,
        victim_level,
        victim_xp,
        victim_kills,
      } => {
        // TODO: real names
        let killer_name = if let Some(_kid) = killer_id {
          "Player".to_string()
        } else {
          "Environment".to_string()
        };
        let victim_name = "Player".to_string();

        let msg = ServerMessage::Death {
          killer_id: killer_id.unwrap_or(0),
          killer_name,
          victim_id,
          victim_name,
          level: victim_level,
          score: victim_xp,
          kills: victim_kills,
        };
        if let Ok(data) = msg.encode() {
          conn.broadcast(data).await;
        }
      }
    }
  }
}
