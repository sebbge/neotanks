pub mod shapes;
pub mod tanks;

mod modules;

use engine::tree::*;

use tanks::*;
pub static EVOLVE_TREE: EvolveTree = EvolveTree(tanks! {
  Cell  => { level: 2,  to: [Basic, Square, ArenaCloser] },
  Basic => { level: 16, to: [Twin] },
  Twin => { level: 24, to: [ArenaCloser] },
  ArenaCloser => { level: 50, to: [] },
  Square => { level: 50, to: [] },
});
