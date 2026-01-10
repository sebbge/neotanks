pub mod shapes;
pub mod tanks;

use engine::{
  entity::tank::TankFactory,
  tree::{EvolveTree, ModelNode, tanks},
};

use tanks::*;
pub static EVOLVE_TREE: EvolveTree = EvolveTree(tanks! {
  Cell  => { level: 0,  to: [Basic] },
  Basic => { level: 16, to: [Twin] },
  Twin => { level: 22, to: [ArenaCloser] },
  ArenaCloser => { level: 23, to: [] },
});
