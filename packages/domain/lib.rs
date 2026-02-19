mod entity;
pub use entity::{bullets, shapes, tanks};

mod modules;

use engine::defs::tree::*;

use entity::tanks::*;
pub static EVOLVE_TREE: EvolveTree = EvolveTree(tanks! {
  // Cell  => { level: 2,  to: [Basic, Square, ArenaCloser] },
  Basic  => { level: 3,  to: [Basic] },
  // Basic => { level: 16, to: [Twin] },
  // Twin => { level: 24, to: [ArenaCloser] },
  // ArenaCloser => { level: 50, to: [] },
  // Square => { level: 50, to: [] },
});
