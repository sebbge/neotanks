mod handler;

use newtanks::{Game, GameHandle, Rate, Rect, WorldSettings};

use axum::{Router, routing::get};
use std::{collections::HashMap, sync::Arc};
use tokio::{net::TcpListener, sync::RwLock};
use tower_http::cors::CorsLayer;

pub struct Games {
  rooms: RwLock<HashMap<String, GameHandle>>,
  lobbies: RwLock<HashMap<String, GameHandle>>,
}
impl Games {
  // public lobbies
  pub async fn create_lobby(&self, lobby_id: &str) -> GameHandle {
    let world_settings = WorldSettings {
      max_players: 50,
      bounds: Rect::square(2000.0),
      shapes_per_area: 30.0,
      shape_spawn_rate_per_area: 0.5,
    };
    let game = Game::new(world_settings, Rate::normal());
    self.lobbies.write().await.insert(lobby_id.to_string(), game.clone());
    game
  }

  pub async fn get_lobby(&self, lobby_id: &str) -> Option<GameHandle> {
    self.lobbies.read().await.get(lobby_id).cloned()
  }

  #[allow(dead_code)]
  pub async fn list(&self) -> Vec<(String, u32)> {
    let lobbies = self.lobbies.read().await;
    let mut result = Vec::new();

    for (id, lobby) in lobbies.iter() {
      result.push((id.clone(), lobby.player_count().await));
    }

    result
  }

  // private rooms
  pub async fn get_room(&self, room_id: &str) -> Option<GameHandle> {
    self.rooms.read().await.get(room_id).cloned()
  }

  #[allow(dead_code)]
  pub async fn create_room(&self, room_id: &str) -> GameHandle {
    let world_settings = WorldSettings {
      max_players: 50,
      bounds: Rect::square(2000.0),
      shapes_per_area: 30.0,
      shape_spawn_rate_per_area: 0.5,
    };
    let game = Game::new(world_settings, Rate::normal());
    self.rooms.write().await.insert(room_id.to_string(), game.clone());
    game
  }
}

#[derive(Clone)]
pub struct Server(Arc<Games>);
impl Server {
  pub fn new() -> Self {
    Self(Arc::new(Games {
      rooms: RwLock::new(HashMap::new()),
      lobbies: RwLock::new(HashMap::new()),
    }))
  }

  pub async fn run(self, port: u16) {
    let service = Router::new()
      .route("/", get(handler::auto))
      .route("/lobby/{id}", get(handler::lobby))
      .route("/room/{id}", get(handler::room))
      .layer(CorsLayer::permissive())
      .with_state(self);
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await.unwrap();

    axum::serve(listener, service).await.unwrap();
  }
}
impl std::ops::Deref for Server {
  type Target = Games;
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}
