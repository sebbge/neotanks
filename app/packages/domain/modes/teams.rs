use super::Standard;
use crate::entity::evolve_tree::EVOLVE_TREE;
use crate::entity::tanks::BaseDrones;
use engine::meta::rules::{Base, Fixture, GameMode, Layout, TankSpawn, WorldRules};
use engine::meta::tank_factory::TankFactory;
use engine::types::{Rect, Team, Vec2};

pub struct Teams;
impl Teams {
  pub(super) const BLUE: Team = 0;
  pub(super) const RED: Team = 1;
  const GREEN: Team = 2;
  const PURPLE: Team = 3;

  const NAMES: [&str; 4] = ["BLUE", "RED", "GREEN", "PURPLE"];

  pub(super) const EDGE: f32 = Standard::ARENA / 2.0;
  const STRIP: f32 = 2007.0;
  pub(super) const CORNER: f32 = 3345.0;

  pub(super) const RULES: WorldRules = WorldRules { base_damage: 200.0, base_push: 4.0, ..Standard::RULES };

  pub(super) const HIVE: TankSpawn = BaseDrones::<12>::spawn;
  const NEST: TankSpawn = BaseDrones::<2>::spawn;
  const STRIP_POSTS: u32 = 12;

  pub fn name(team: Team) -> &'static str {
    Self::NAMES.get(team as usize).copied().unwrap_or("UNKNOWN")
  }

  const fn area(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
  }

  const fn strip(left: bool) -> Rect {
    let (e, s) = (Self::EDGE, Self::STRIP);
    if left { Self::area(-e, -e, -e + s, e) } else { Self::area(e - s, -e, e, e) }
  }

  pub(super) const fn corner(left: bool, top: bool) -> Rect {
    let (e, c) = (Self::EDGE, Self::CORNER);
    let (x0, x1) = if left { (-e, -e + c) } else { (e - c, e) };
    let (y0, y1) = if top { (-e, -e + c) } else { (e - c, e) };
    Self::area(x0, y0, x1, y1)
  }

  pub(super) fn garrison(bases: &[Base], posts: u32, spawn: TankSpawn) -> Vec<Fixture> {
    bases
      .iter()
      .filter(|b| b.guard)
      .flat_map(|base| {
        let (min, max) = base.area.split();
        let (w, h) = (max - min).split();
        let along = if w >= h { Vec2::new(w, 0.0) } else { Vec2::new(0.0, h) };
        let start = base.area.center() - along * 0.5;
        (0..posts).map(move |i| Fixture {
          spawn,
          name: base.name,
          pos: start + along * ((i as f32 + 0.5) / posts as f32),
          team: base.team,
          holds: None,
        })
      })
      .collect()
  }

  fn two() -> Layout {
    let bases = vec![
      Base::home(Self::BLUE, "Blue Base", Self::strip(true)),
      Base::home(Self::RED, "Red Base", Self::strip(false)),
    ];
    let fixtures = Self::garrison(&bases, Self::STRIP_POSTS, Self::NEST);
    Layout { bases, fixtures }
  }

  fn four() -> Layout {
    let bases = vec![
      Base::home(Self::BLUE, "Blue Base", Self::corner(true, true)),
      Base::home(Self::RED, "Red Base", Self::corner(false, false)),
      Base::home(Self::GREEN, "Green Base", Self::corner(true, false)),
      Base::home(Self::PURPLE, "Purple Base", Self::corner(false, true)),
    ];
    let fixtures = Self::garrison(&bases, 1, Self::HIVE);
    Layout { bases, fixtures }
  }
}

pub static TEAMS2: GameMode = GameMode {
  name: "2 Teams",
  arena: Standard::ARENA,
  bots: 24,
  rules: Teams::RULES,
  tree: &EVOLVE_TREE,
  shapes: Standard::shape,
  layout: Teams::two,
  winner: GameMode::no_winner,
};

pub static TEAMS4: GameMode = GameMode {
  name: "4 Teams",
  arena: Standard::ARENA,
  bots: 24,
  rules: Teams::RULES,
  tree: &EVOLVE_TREE,
  shapes: Standard::shape,
  layout: Teams::four,
  winner: GameMode::no_winner,
};
