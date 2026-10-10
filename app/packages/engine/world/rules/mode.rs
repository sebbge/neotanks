use super::{WorldRules, tree::EvolveTree};
use crate::types::{Rect, Team, Vec2};
use crate::world::ShapeSpawner;

pub struct GameMode {
  pub name: &'static str,
  pub arena: f32,
  pub bots: u32,
  pub rules: WorldRules,
  pub tree: &'static EvolveTree,
  pub shapes: ShapeSpawner,
  pub bases: &'static [Base],
}

pub struct Base {
  pub team: Team,
  pub name: &'static str,
  pub area: Rect,
}
impl Base {
  pub fn guards_against(&self, team: Option<Team>) -> bool {
    team != Some(self.team)
  }

  pub fn outward(&self, arena: &Rect) -> Vec2 {
    let away = arena.center() - self.area.center();
    if away.length_squared() > 0.0 { away.normalized() } else { Vec2::new(1.0, 0.0) }
  }
}
