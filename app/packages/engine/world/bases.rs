use super::{SimEvent, World, rules::Base};
use crate::types::Team;

impl World {
  #[inline]
  pub fn bases(&self) -> &[Base] {
    &self.bases
  }

  #[inline]
  pub fn bases_version(&self) -> u32 {
    self.bases_version
  }

  pub fn base(&self, idx: u8) -> Option<&Base> {
    self.bases.get(idx as usize)
  }

  pub fn home(&self, team: Team) -> Option<&Base> {
    self.bases.iter().find(|b| b.guard && b.team == Some(team))
  }

  pub(super) fn sync_bases(&mut self) {
    for event in &self.sim.events {
      let SimEvent::SetTeam { id, team } = *event else { continue };
      for base in self.bases.iter_mut().filter(|b| b.holder == Some(id)) {
        base.team = team;
        self.bases_version = self.bases_version.wrapping_add(1);
      }
    }
  }
}
