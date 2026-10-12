use super::{Standard, Teams};
use crate::entity::evolve_tree::EVOLVE_TREE;
use crate::entity::tanks::{DestroyerDominator, GunnerDominator, TrapperDominator};
use engine::entity::Tank;
use engine::meta::rules::{Base, Fixture, GameMode, Layout, TankSpawn, WorldRules};
use engine::meta::tank_factory::TankFactory;
use engine::types::{Rect, Team, Vec2};
use engine::world::World;
use rand::Rng;

struct Domination;
impl Domination {
  const ZONE: f32 = Teams::CORNER / 2.0;
  const POST: f32 = Teams::EDGE / 2.5;
  const POSTS: [(&str, f32, f32); 4] = [
    ("SE Dominator", 1.0, 1.0),
    ("SW Dominator", -1.0, 1.0),
    ("NW Dominator", -1.0, -1.0),
    ("NE Dominator", 1.0, -1.0),
  ];

  const DOMINATORS: [TankSpawn; 3] = [DestroyerDominator::spawn, GunnerDominator::spawn, TrapperDominator::spawn];

  const RULES: WorldRules =
    WorldRules { shape_xp_multiplier: 2.0, bullet_tank_damage: 0.5, leader_arrow: false, ..Teams::RULES };

  fn layout() -> Layout {
    let top = rand::rng().random_bool(0.5);
    let mut bases = vec![
      Base::home(Teams::BLUE, "Blue Base", Teams::corner(true, top)),
      Base::home(Teams::RED, "Red Base", Teams::corner(false, !top)),
    ];
    let mut fixtures = Teams::garrison(&bases, 1, Teams::HIVE);
    for (name, sx, sy) in Self::POSTS {
      let pos = Vec2::new(sx * Self::POST, sy * Self::POST);
      fixtures.push(Fixture { spawn: Self::dominator, name: "Dominator", pos, team: None, holds: Some(bases.len()) });
      bases.push(Base::zone(name, Rect::squarec(pos, Self::ZONE)));
    }
    Layout { bases, fixtures }
  }

  fn dominator(tid: u32, pos: Vec2, name: String) -> Tank {
    Self::DOMINATORS[rand::rng().random_range(0..Self::DOMINATORS.len())](tid, pos, name)
  }

  fn winner(world: &World) -> Option<Team> {
    let mut held = world.bases().iter().filter(|b| b.holder.is_some()).map(|b| b.team);
    let first = held.next()??;
    held.all(|team| team == Some(first)).then_some(first)
  }
}

pub static DOMINATION: GameMode = GameMode {
  name: "Domination",
  arena: Standard::ARENA,
  bots: 24,
  rules: Domination::RULES,
  tree: &EVOLVE_TREE,
  shapes: Standard::shape,
  layout: Domination::layout,
  winner: Domination::winner,
};
