use crate::{
  entity::tank::{Evolution, Tank, TankData, TankModel, TankRenDef},
  types::{Id, ModelId, geo::Vec2},
};

pub struct ModelNode {
  pub model: &'static TankModel,
  pub required_level: u32,
  pub evolves_to: &'static [ModelId],
  pub spawn: fn(id: Id, pos: Vec2, name: String) -> Tank,
  pub spawn_from: fn(prev: &TankData) -> Tank,
}

pub struct EvolveTree(pub &'static [ModelNode]);
impl EvolveTree {
  fn ren_def(&self, node: &ModelNode) -> TankRenDef {
    let to = node
      .evolves_to
      .iter()
      .filter_map(|&mid| {
        self.node(mid).map(|_target| Evolution {
          mid,
          level: node.required_level,
        })
      })
      .collect();

    TankRenDef {
      mid: node.model.mid,
      to,
      bbox: node.model.bbox.clone(),
      cannons: node.model.cannons.iter().map(|c| c.render_ref(node.model.bbox.radius)).collect(),
    }
  }

  pub fn render_defs(&self) -> Vec<TankRenDef> {
    self.0.iter().map(|n| self.ren_def(n)).collect()
  }

  fn node(&self, mid: ModelId) -> Option<&'static ModelNode> {
    self.0.iter().find(|n| n.model.mid == mid)
  }

  fn can_evolve(&self, from: ModelId, to: ModelId) -> bool {
    self.node(from).is_some_and(|n| n.evolves_to.contains(&to))
  }

  pub fn spawn(&self, mid: ModelId, id: Id, pos: Vec2, name: String) -> Option<Tank> {
    self.node(mid).map(|n| (n.spawn)(id, pos, name))
  }

  pub fn spawn_from(&self, (from, to): (ModelId, ModelId), prev: &TankData) -> Option<Tank> {
    if prev.mid != from {
      return None;
    }
    if !self.can_evolve(from, to) {
      return None;
    }

    let source = self.node(from)?;
    if (prev.level as u32) < source.required_level {
      return None;
    }

    let target = self.node(to)?;
    Some((target.spawn_from)(prev))
  }
}

#[macro_export]
macro_rules! tanks {
  (
    $($from:ty => {
      level: $level:expr,
      to: [$($to:ty),* $(,)?]
    }),* $(,)?
  ) => {
    &[$(
      ModelNode {
        model: &<$from as TankFactory>::MODEL,
        required_level: $level,
        evolves_to: &[$(<$to as TankFactory>::ID,)*],
        spawn: <$from as TankFactory>::spawn,
        spawn_from: <$from as TankFactory>::spawn_from,
      },
    )*]
  };
}
pub use crate::tanks;
