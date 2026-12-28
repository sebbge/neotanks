use super::camera::Camera;
use crate::protocol::output::ClientView;

pub struct Session {
  pub view: ClientView,
  pub camera: Camera,
}
impl Session {
  pub fn new(player_id: u32) -> Self {
    Self { view: ClientView::new(player_id), camera: Camera::new() }
  }
}
