use crate::protocol::output::Viewpoint;
use engine::types::Vec2;
use engine::world::{GridEntity, SimEvent, View, World};

pub struct Camera {
  target: Option<GridEntity>,
  pos: Vec2,
}
impl Camera {
  pub fn new() -> Self {
    Self { target: None, pos: Vec2::ZERO }
  }

  pub fn follow(&mut self, target: GridEntity) {
    self.target = Some(target);
  }

  pub fn follow_kills(&mut self, events: &[SimEvent]) {
    for _ in 0..events.len() {
      let Some(target) = self.target else { return };
      let killer = events.iter().find_map(|e| match *e {
        SimEvent::Kill { victim, killer } if victim == target => Some(killer),
        _ => None,
      });
      let Some(killer) = killer else { return };
      self.target = Some(killer);
    }
  }

  pub fn stop(&mut self) {
    self.target = None;
  }

  pub fn viewpoint(&mut self, world: &World, player_id: u32) -> Viewpoint {
    if let Some(t) = world.tank(player_id) {
      return Viewpoint { center: t.pos, fov: t.fov.actual(), target: None };
    }
    let target = self.target.and_then(|key| match key {
      GridEntity::Base(team) => world.base(team).map(|b| b.area.center()),
      key => world.entity(key).map(|e| e.pos),
    });
    match target {
      Some(pos) => self.pos = pos,
      None => {
        self.target = None;
        self.pos = world.bounds().center();
      }
    }
    Viewpoint { center: self.pos, fov: View::SPECTATE_FOV, target: self.target }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use domain::modes::FFA;

  fn kills(pairs: &[(GridEntity, GridEntity)]) -> Vec<SimEvent> {
    pairs.iter().map(|&(victim, killer)| SimEvent::Kill { victim, killer }).collect()
  }

  #[test]
  fn follow_kill_chain() {
    let (a, b, c) = (GridEntity::Tank(10), GridEntity::Shape(3), GridEntity::Tank(11));
    let mut camera = Camera::new();
    camera.follow(a);
    camera.follow_kills(&kills(&[(b, c), (a, b)]));
    assert_eq!(camera.target, Some(c));
    camera.follow_kills(&kills(&[(GridEntity::Tank(99), a)]));
    assert_eq!(camera.target, Some(c));
  }

  #[test]
  fn mutual_kills_stop() {
    let (a, b) = (GridEntity::Tank(10), GridEntity::Tank(11));
    let mut camera = Camera::new();
    camera.follow(a);
    camera.follow_kills(&kills(&[(a, b), (b, a)]));
    assert!(matches!(camera.target, Some(k) if k == a || k == b));
  }

  #[test]
  fn lost_target_returns_to_center() {
    let world = World::new(&FFA);
    let mut camera = Camera::new();
    camera.follow(GridEntity::Tank(100));
    let viewpoint = camera.viewpoint(&world, 1);
    assert_eq!(viewpoint.center, world.bounds().center());
    assert_eq!(viewpoint.target, None);
  }
}
