use engine::meta::rules::tree::*;

use super::tanks::*;
pub static EVOLVE_TREE: EvolveTree = EvolveTree(tanks! {
  Basic       => { level: 15, to: [Twin, Sniper, MachineGun, FlankGuard, Trapper] },
  // A class (Tier 1)
  Twin        => { level: 30, to: [TripleShot, QuadTank, TwinFlank] },
  Sniper      => { level: 30, to: [Assassin, Trapper, Overseer, Sentry] },
  MachineGun  => { level: 30, to: [Destroyer] },
  FlankGuard  => { level: 30, to: [TriAngle, QuadTank, TwinFlank, Sentry] },
  Trapper     => { level: 30, to: [HTrapper, MegaTrapper, MegaHTrapper] },
  // B class (Tier 2)
  TripleShot  => { level: 45, to: [] },
  QuadTank    => { level: 45, to: [OctoTank] },
  TriAngle    => { level: 45, to: [] },
  Destroyer   => { level: 45, to: [] },
  TwinFlank   => { level: 45, to: [] },
  Assassin    => { level: 45, to: [] },
  Overseer    => { level: 45, to: [] },
  Sentry      => { level: 45, to: [Bastion] },
  HTrapper    => { level: 45, to: [MegaHTrapper] },
  // C class (Tier 3)
  OctoTank    => { level: 45, to: [] },
  MegaTrapper => { level: 45, to: [] },
  MegaHTrapper => { level: 45, to: [] },
  Bastion     => { level: 45, to: [] },
  // dev tanks
  ArenaCloser => { level: 75, to: [] },
  DestroyerDominator => { level: 75, to: [] },
  GunnerDominator    => { level: 75, to: [] },
  TrapperDominator   => { level: 75, to: [] },
});

#[cfg(test)]
mod tests {
  use super::EVOLVE_TREE;
  use crate::entity::tanks::ArenaCloser;
  use engine::entity::Physics;
  use engine::meta::tank_factory::TankFactory;
  use engine::types::Vec2;

  #[test]
  fn arena_closer_is_a_teamless_unranked_wall() {
    let mut closer = ArenaCloser::spawn(1, Vec2::ZERO, String::new());
    assert!(!closer.traits.ranked);
    assert!(!closer.set_team(Some(1)));
    assert_eq!(closer.paint, ArenaCloser::PAINT);
  }

  #[test]
  fn tanks_are_found_by_name() {
    let mid = ArenaCloser::MODEL.mid;
    assert_eq!(EVOLVE_TREE.find("ArenaCloser"), Some(mid));
    assert_eq!(EVOLVE_TREE.find("arena closer"), Some(mid));
    assert_eq!(EVOLVE_TREE.find("nope"), None);
    assert_eq!(EVOLVE_TREE.name(mid), Some("ArenaCloser"));
  }

  #[test]
  fn every_bullet_wears_out_on_hit() {
    for node in EVOLVE_TREE.0.iter().filter(|n| n.model.mid != ArenaCloser::MODEL.mid) {
      let tank = (node.spawn)(1, Vec2::ZERO, String::new());
      for cannon in tank.cannons() {
        let mut bullet = cannon.barrel.bullet.create(&tank, cannon, 0, Vec2::ZERO, Vec2::new(1.0, 0.0));
        let before = bullet.health;
        bullet.hit(0.5);
        assert!(bullet.health < before, "bullets of tank model {} ignore damage", node.model.mid);
      }
    }
  }
}
