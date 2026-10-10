use super::Standard;
use crate::entity::evolve_tree::EVOLVE_TREE;
use engine::meta::rules::{Base, GameMode, WorldRules};
use engine::types::{Rect, Team, Vec2};

struct Teams;
impl Teams {
  const BLUE: Team = 0;
  const RED: Team = 1;
  const GREEN: Team = 2;
  const PURPLE: Team = 3;

  const EDGE: f32 = Standard::ARENA / 2.0;
  const STRIP: f32 = 2007.0;
  const CORNER: f32 = 3345.0;

  const RULES: WorldRules = WorldRules { base_damage: 200.0, base_push: 4.0, ..Standard::RULES };

  const fn area(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
  }

  const fn strip(left: bool) -> Rect {
    let (e, s) = (Self::EDGE, Self::STRIP);
    if left { Self::area(-e, -e, -e + s, e) } else { Self::area(e - s, -e, e, e) }
  }

  const fn corner(left: bool, top: bool) -> Rect {
    let (e, c) = (Self::EDGE, Self::CORNER);
    let (x0, x1) = if left { (-e, -e + c) } else { (e - c, e) };
    let (y0, y1) = if top { (-e, -e + c) } else { (e - c, e) };
    Self::area(x0, y0, x1, y1)
  }
}

pub static TEAMS2: GameMode = GameMode {
  name: "2 Teams",
  arena: Standard::ARENA,
  bots: 0,
  rules: Teams::RULES,
  tree: &EVOLVE_TREE,
  shapes: Standard::shape,
  bases: &[
    Base { team: Teams::BLUE, name: "Blue Base", area: Teams::strip(true) },
    Base { team: Teams::RED, name: "Red Base", area: Teams::strip(false) },
  ],
};

pub static TEAMS4: GameMode = GameMode {
  name: "4 Teams",
  arena: Standard::ARENA,
  bots: 0,
  rules: Teams::RULES,
  tree: &EVOLVE_TREE,
  shapes: Standard::shape,
  bases: &[
    Base { team: Teams::BLUE, name: "Blue Base", area: Teams::corner(true, true) },
    Base { team: Teams::RED, name: "Red Base", area: Teams::corner(false, false) },
    Base { team: Teams::GREEN, name: "Green Base", area: Teams::corner(true, false) },
    Base { team: Teams::PURPLE, name: "Purple Base", area: Teams::corner(false, true) },
  ],
};
