mod handler;

use crate::protocol::{ClientMessage, ServerMessage};
use axum::{Router, routing::get};
use game::{Game, Vec2};
use std::{collections::HashMap, sync::Arc};
use tokio::{net::TcpListener, sync::RwLock};
use tower_http::cors::CorsLayer;

pub struct Server {
  // games: RwLock<HashMap<String, Arc<Game>>>,
  lobbies: RwLock<HashMap<String, Arc<Game>>>,
}
impl Server {
  pub fn new() -> Self {
    Self {
      // games: RwLock::new(HashMap::new()),
      lobbies: RwLock::new(HashMap::new()),
    }
  }

  pub async fn run(self, port: u16) {
    let service = Router::new()
      .route("/", get(handler::auto))
      .route("/lobby/{id}", get(handler::lobby))
      .route("/room/{id}", get(handler::room))
      .layer(CorsLayer::permissive())
      .with_state(Arc::new(self));

    let ip = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(ip).await.unwrap();
    axum::serve(listener, service).await.unwrap();
  }

  async fn handle(game: Arc<Game>, player_id: u32, client_msg: ClientMessage) {
    match client_msg {
      ClientMessage::Join { name } => {
        game.add_player(player_id, name).await;

        let bounds = game.get_world_bounds().await;
        let msg = ServerMessage::Welcome { player_id, bounds };
        if let Ok(data) = msg.encode() {
          game.send_to(player_id, data).await;
        }

        println!("Player {} joined", player_id);
      }

      ClientMessage::Input {
        move_x,
        move_y,
        target_angle,
        shooting,
      } => {
        let new_pos = Vec2::new(move_x, move_y);
        game.update_player_input(player_id, new_pos, target_angle, shooting).await;
      }

      ClientMessage::Upgrade { stat_index } => {
        game.upgrade_stat(player_id, stat_index).await;
      }

      ClientMessage::Ping { timestamp } => {
        let msg = ServerMessage::Pong { timestamp };
        if let Ok(data) = msg.encode() {
          game.send_to(player_id, data).await;
        }
      }
    }
  }

  //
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
    game.start(game::TickRate::UltraHigh, handler::on_tick);
    lobbies.insert(lobby_id.to_string(), game.clone());
    game
  }

  pub async fn find_available(&self) -> Arc<Game> {
    let lobbies = self.lobbies.read().await;

    for (_id, lobby) in lobbies.iter() {
      if lobby.player_count().await < lobby.get_max_players() {
        return lobby.clone();
      }
    }
    drop(lobbies);

    let new_id = format!("lobby-{}", 1); // todo: crate::lobby_id()
    self.get_or_create(&new_id).await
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
}
