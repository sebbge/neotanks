use axum::extract::{Path, State, ws::WebSocketUpgrade};
use axum::{response::Response, routing};
use dashmap::DashMap;
use std::sync::{Arc, atomic::AtomicU32};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

use controller::{Game, GameHandle, Rate, world::World};

mod client;
use client::Client;

pub struct InnerServer {
  ids: AtomicU32,
  pub(super) clients: DashMap<u32, Client>,
  pub(super) games: DashMap<String, GameHandle>,
}

#[derive(Clone)]
pub struct Server(Arc<InnerServer>);
impl Server {
  pub(super) fn new() -> Self {
    Self(Arc::new(InnerServer { clients: DashMap::new(), games: DashMap::new(), ids: AtomicU32::new(1) }))
  }

  pub(super) async fn run(self, port: u16) {
    let service = axum::Router::new()
      .route("/", routing::get(Self::on_conn))
      .route("/{gid}", routing::get(Self::on_conn))
      .layer(CorsLayer::permissive())
      .with_state(self);
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await.unwrap();
    axum::serve(listener, service).await.unwrap();
  }

  async fn on_conn(ws: WebSocketUpgrade, gid: Option<Path<String>>, State(server): State<Server>) -> Response {
    println!("test");
    let gid = gid.map(|Path(g)| g);
    ws.on_upgrade(move |socket| Client::dispatch(socket, gid, server))
  }

  fn connect(&self, client: &Client) {
    println!("@{} Connected", client.id);
    self.clients.insert(client.id, client.clone());
  }

  async fn disconnect(&self, cid: u32) {
    if let Some((_, client)) = self.clients.remove(&cid) {
      println!("@{} Disconnected", client.id);
      if let Some(game) = client.game {
        game.disconnect(client.id).await;
      }
    }
  }
}

impl Server {
  pub fn client_id(&self) -> u32 {
    self.ids.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
  }

  pub fn create_game(&self, gid: &str, world: impl World, rate: Rate) {
    let game = Game::new(gid, world, rate);
    self.games.insert(game.id.clone(), game);
  }
}

impl std::ops::Deref for Server {
  type Target = InnerServer;
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}
