use super::{GridEntity, Perception};
use crate::entity::bullet::factory::Claim;
use crate::types::Team;
use crate::world::sim::Step;

#[non_exhaustive]
pub struct Ctx<'a> {
  pub σ: &'a Step<'a>,
  pub world: &'a Perception,
  pub fx: &'a mut Effects,
}

pub enum Effect {
  Convert { owner: u32, shape: u32, into: &'static Claim },
  Heal { tank: u32, amount: f32 },
}

#[derive(Default)]
pub struct Effects(Vec<Effect>);
impl Effects {
  pub fn push(&mut self, effect: Effect) {
    self.0.push(effect);
  }

  pub fn convert(&mut self, owner: u32, shape: u32, into: &'static Claim) {
    self.push(Effect::Convert { owner, shape, into });
  }

  pub fn heal(&mut self, tank: u32, amount: f32) {
    self.push(Effect::Heal { tank, amount });
  }

  pub(super) fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  pub(super) fn drain(&mut self) -> impl Iterator<Item = Effect> + '_ {
    self.0.drain(..)
  }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SimEvent {
  Kill { victim: GridEntity, killer: GridEntity },
  Vanish(GridEntity),
  SetTeam { id: u32, team: Option<Team> },
}
impl SimEvent {
  pub(super) fn kill(victim: GridEntity, killer: GridEntity) -> Self {
    Self::Kill { victim, killer }
  }
}
