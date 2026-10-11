use super::{WorldRules, tree::EvolveTree};
use crate::entity::Tank;
use crate::types::{Allegiance, Rect, Team, Vec2};
use crate::world::{ShapeSpawner, World};

pub struct GameMode {
  pub name: &'static str,
  pub arena: f32,
  pub bots: u32,
  pub rules: WorldRules,
  pub tree: &'static EvolveTree,
  pub shapes: ShapeSpawner,
  pub layout: fn() -> Layout,
  pub winner: fn(&World) -> Option<Team>,
}
impl GameMode {
  pub fn no_winner(_: &World) -> Option<Team> {
    None
  }
}

#[derive(Default)]
pub struct Layout {
  pub bases: Vec<Base>,
  pub fixtures: Vec<Fixture>,
}

#[derive(Clone)]
pub struct Base {
  pub name: &'static str,
  pub area: Rect,
  pub team: Option<Team>,
  pub guard: bool,
  pub holder: Option<u32>,
}
impl Base {
  pub const fn home(team: Team, name: &'static str, area: Rect) -> Self {
    Self { name, area, team: Some(team), guard: true, holder: None }
  }

  pub const fn zone(name: &'static str, area: Rect) -> Self {
    Self { name, area, team: None, guard: false, holder: None }
  }

  pub fn guards_against(&self, team: Option<Team>) -> bool {
    self.guard && team != self.team
  }

  pub fn shelters(&self, team: Option<Team>) -> bool {
    self.guard && self.team.allied(team)
  }

  pub fn outward(&self, arena: &Rect) -> Vec2 {
    let away = arena.center() - self.area.center();
    if away.length_squared() > 0.0 { away.normalized() } else { Vec2::new(1.0, 0.0) }
  }
}

pub type TankSpawn = fn(u32, Vec2, String) -> Tank;

pub struct Fixture {
  pub spawn: TankSpawn,
  pub name: &'static str,
  pub pos: Vec2,
  pub team: Option<Team>,
  pub holds: Option<usize>,
}

#[cfg(test)]
mod tests {
  use super::Base;
  use crate::types::{Rect, Vec2};

  #[test]
  fn only_guarded_bases_protect_their_team() {
    let area = Rect::new(Vec2::ZERO, Vec2::splat(100.0));
    let home = Base::home(1, "home", area);
    assert!(home.guards_against(None));
    assert!(home.guards_against(Some(2)));
    assert!(!home.guards_against(Some(1)));
    assert!(home.shelters(Some(1)));
    assert!(!home.shelters(None));

    let zone = Base { team: Some(1), ..Base::zone("zone", area) };
    assert!(!zone.guards_against(Some(2)));
    assert!(!zone.shelters(Some(1)));
  }
}
