use super::Standard;
use crate::entity::evolve_tree::EVOLVE_TREE;
use engine::meta::rules::GameMode;

pub static FFA: GameMode = GameMode {
  name: "Free For All",
  arena: Standard::ARENA,
  bots: 0,
  rules: Standard::RULES,
  tree: &EVOLVE_TREE,
  shapes: Standard::shape,
  bases: &[],
};
