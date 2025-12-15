use crate::game::Game;
use axum::{Router, routing::get};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::{net::TcpListener, sync::RwLock};
use tower_http::cors::CorsLayer;

mod protocol;
pub use protocol::*;
mod handler;
use handler::*;

pub struct Server {
  lobbies: RwLock<HashMap<String, Arc<Game>>>,
  max_players_per_lobby: u64,
}
impl Server {
  pub fn new() -> Self {
    Self {
      lobbies: RwLock::new(HashMap::new()),
      max_players_per_lobby: 50,
    }
  }

  pub async fn run(self, port: u16) {
    let service = Router::new()
      .route("/", get(ws_handler_auto))
      .route("/lobby/{id}", get(ws_handler_lobby))
      .route("/room/{id}", get(ws_handler_room))
      .layer(CorsLayer::permissive())
      .with_state(Arc::new(self));

    let ip = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(ip).await.unwrap();
    axum::serve(listener, service).await.unwrap();
  }

  pub async fn get_or_create(&self, lobby_id: &str) -> Arc<Game> {
    {
      let lobbies = self.lobbies.read().await;
      if let Some(lobby) = lobbies.get(lobby_id) {
        return lobby.clone();
      }
    }

    let mut lobbies = self.lobbies.write().await;
    if let Some(lobby) = lobbies.get(lobby_id) {
      return lobby.clone();
    }

    let game = Game::new();
    game.clone().start();
    lobbies.insert(lobby_id.to_string(), game.clone());
    game
  }

  pub async fn find_available(&self) -> Arc<Game> {
    let lobbies = self.lobbies.read().await;

    for (_id, lobby) in lobbies.iter() {
      if lobby.player_count().await < self.max_players_per_lobby {
        return lobby.clone();
      }
    }
    drop(lobbies);

    let new_id = format!("lobby-{}", crate::lobby_id());
    self.get_or_create(&new_id).await
  }

  #[allow(dead_code)]
  pub async fn list(&self) -> Vec<(String, u64)> {
    let lobbies = self.lobbies.read().await;
    let mut result = Vec::new();

    for (id, lobby) in lobbies.iter() {
      result.push((id.clone(), lobby.player_count().await));
    }

    result
  }
}
