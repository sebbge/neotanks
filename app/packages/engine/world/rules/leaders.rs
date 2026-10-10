use crate::entity::Tank;
use crate::types::Paint;

#[derive(Default)]
pub struct LeaderEntry {
  pub id: u32,
  pub mid: u16,
  pub name: String,
  pub paint: Paint,
  pub level: u8,
  pub score: u32,
}

#[derive(Default)]
pub struct Leaderboard {
  pub entries: Vec<LeaderEntry>,
  pub total: u32,
}
impl Leaderboard {
  pub(crate) fn refresh<'a>(&mut self, tanks: impl Iterator<Item = &'a Tank>, size: usize) {
    let mut top: Vec<&Tank> = tanks.collect();
    self.total = top.len() as u32;
    top.sort_unstable_by(|a, b| b.xp.cmp(&a.xp).then(a.id.cmp(&b.id)));
    top.truncate(size);

    self.entries.resize_with(top.len(), LeaderEntry::default);
    for (entry, tank) in self.entries.iter_mut().zip(top) {
      entry.id = tank.id;
      entry.mid = tank.mid;
      entry.name.clone_from(&tank.name);
      entry.paint = tank.paint;
      entry.level = tank.level;
      entry.score = tank.xp;
    }
  }
}
