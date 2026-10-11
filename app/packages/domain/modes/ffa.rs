use super::Standard;
use crate::entity::evolve_tree::EVOLVE_TREE;
use engine::meta::rules::{GameMode, Layout};

pub static FFA: GameMode = GameMode {
  name: "Free For All",
  arena: Standard::ARENA,
  bots: 24,
  rules: Standard::RULES,
  tree: &EVOLVE_TREE,
  shapes: Standard::shape,
  layout: Layout::default,
  winner: GameMode::no_winner,
};
