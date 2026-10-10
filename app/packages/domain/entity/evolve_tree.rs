use engine::meta::rules::tree::*;

use super::tanks::*;
pub static EVOLVE_TREE: EvolveTree = EvolveTree(tanks! {
  // A class (Tier 1 & 2)
  Basic       => { level: 15, to: [Twin, Sniper, MachineGun, FlankGuard] },
  Twin        => { level: 30, to: [TripleShot, QuadTank, TwinFlank] },
  Sniper      => { level: 30, to: [Assassin] },
  MachineGun  => { level: 30, to: [Destroyer] },
  FlankGuard  => { level: 30, to: [TriAngle, QuadTank, TwinFlank] },
  // B class (Tier 2)
  TripleShot  => { level: 45, to: [] },
  QuadTank    => { level: 45, to: [OctoTank] },
  TriAngle    => { level: 45, to: [] },
  Destroyer   => { level: 45, to: [] },
  TwinFlank   => { level: 45, to: [] },
  Assassin    => { level: 45, to: [] },
  // C class (Tier 3)
  OctoTank    => { level: 45, to: [] },
  // dev tanks
  ArenaCloser => { level: 75, to: [] },
});

// TODO: game rule settings instead of global
