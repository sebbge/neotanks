use crate::game::GameState;
use axum::{Router, routing::get};
use std::collections::HashMap;
use std::{sync::Arc, time::Duration};
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

mod protocol;
pub use protocol::*;
mod handler;
use handler::*;

const TICK_RATE: u64 = 60;

pub struct Server {
  lobbies: RwLock<HashMap<String, Arc<GameState>>>,
  max_players_per_lobby: u64,
}

impl Server {
  pub fn new() -> Arc<Self> {
    Arc::new(Self {
      lobbies: RwLock::new(HashMap::new()),
      max_players_per_lobby: 50,
    })
  }

  pub async fn run(self: Arc<Self>) {
    let app = Router::new()
      .route("/ws", get(ws_handler_auto))
      .route("/ws/lobby/{id}", get(ws_handler_lobby))
      .route("/ws/room/{id}", get(ws_handler_room))
      .layer(CorsLayer::permissive())
      .with_state(self);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    println!("Game server running on http://localhost:3001");
    axum::serve(listener, app).await.unwrap();
  }

  fn start_game_loop(game: Arc<GameState>) {
    tokio::spawn(async move {
      let mut interval = tokio::time::interval(Duration::from_millis(1000 / TICK_RATE));
      let dt = 1.0 / TICK_RATE as f32;

      loop {
        interval.tick().await;
        game.tick(dt).await;
      }
    });
  }

  pub async fn get_or_create(&self, lobby_id: &str) -> Arc<GameState> {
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

    let new_lobby = Arc::new(GameState::new());
    Self::start_game_loop(new_lobby.clone());
    lobbies.insert(lobby_id.to_string(), new_lobby.clone());
    println!("Created new lobby: {}", lobby_id);
    new_lobby
  }

  pub async fn find_available(&self) -> Arc<GameState> {
    let lobbies = self.lobbies.read().await;

    for (id, lobby) in lobbies.iter() {
      if lobby.player_count().await < self.max_players_per_lobby {
        println!("Joining existing lobby: {}", id);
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
