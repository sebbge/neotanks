use crate::protocol::output::Viewpoint;
use engine::types::Vec2;
use engine::world::{GridEntity, View, WorldManager};

pub struct Camera {
  target: Option<GridEntity>,
  pos: Vec2,
}
impl Camera {
  pub fn new() -> Self {
    Self { target: None, pos: Vec2::ZERO }
  }

  pub fn follow(&mut self, target: GridEntity, pos: Vec2) {
    self.target = Some(target);
    self.pos = pos;
  }

  pub fn stop(&mut self) {
    self.target = None;
  }

  pub fn viewpoint(&mut self, world: &WorldManager, player_id: u32) -> Viewpoint {
    if let Some(t) = world.tank(player_id) {
      return Viewpoint { center: t.pos, fov: t.fov.actual() };
    }
    if let Some(key) = self.target
      && let Some(e) = world.entity(key)
    {
      self.pos = e.pos;
    }
    Viewpoint { center: self.pos, fov: View::SPECTATE_FOV }
  }
}
