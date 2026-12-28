use super::defs::{CannonDef, PartDef, TankDef, TurretDef};
use crate::{
  entity::tank::{
    Tank, TankData,
    factory::{TankModel, TankTraits},
  },
  types::{Tags, Vec2},
};

pub struct Evolution {
  pub mid: u16,
  pub level: u32,
}

pub struct ModelNode {
  pub name: &'static str,
  pub model: &'static TankModel,
  pub evolves_to: &'static [u16],
  pub required_level: u32,
  pub spawn: fn(tid: u32, pos: Vec2, name: String) -> Tank,
  pub spawn_from: fn(prev: &TankData) -> Tank,
}

#[derive(Clone, Copy)]
pub struct EvolveTree {
  pub nodes: &'static [ModelNode],
  pub tags: &'static [&'static str],
}
impl EvolveTree {
  fn def(&self, node: &ModelNode) -> TankDef {
    let to = node
      .evolves_to
      .iter()
      .filter_map(|&mid| self.node(mid).map(|_target| Evolution { mid, level: node.required_level }))
      .collect();

    let unit = node.model.bbox.radius;
    TankDef {
      mid: node.model.mid,
      name: node.name,
      class: node.model.class,
      tags: self.tag_names(node.model.traits.tags),
      to,
      bbox: node.model.bbox.clone(),
      cannons: node
        .model
        .mounts()
        .map(|(turret, c)| CannonDef {
          dist: c.dist / unit,
          angle_offset: c.angle_offset.to_radians(),
          bbox: c.bbox.clone(),
          parts: c.parts.iter().map(|p| PartDef { offset: p.offset / unit, bbox: p.bbox.clone() }).collect(),
          retract: c.retract,
          bullet_bbox: c.bullet.bbox.clone(),
          turret,
        })
        .collect(),
      turrets: node
        .model
        .turrets
        .iter()
        .map(|t| TurretDef { offset: t.offset / unit, radius: t.radius / unit })
        .collect(),
    }
  }

  fn tag_names(&self, tags: Tags) -> Vec<&'static str> {
    self.tags.iter().enumerate().filter(|&(bit, _)| tags.has(Tags(1 << bit))).map(|(_, &name)| name).collect()
  }

  pub fn defs(&self) -> Vec<TankDef> {
    self.nodes.iter().map(|n| self.def(n)).collect()
  }

  fn node(&self, mid: u16) -> Option<&'static ModelNode> {
    self.nodes.iter().find(|n| n.model.mid == mid)
  }

  pub fn traits(&self, mid: u16) -> Option<TankTraits> {
    self.node(mid).map(|n| n.model.traits)
  }

  pub fn options(&self, mid: u16) -> Option<(u32, &'static [u16])> {
    self.node(mid).map(|n| (n.required_level, n.evolves_to))
  }

  pub fn find(&self, name: &str) -> Option<u16> {
    let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    let name = plain(name);
    self.nodes.iter().find(|n| plain(n.name) == name).map(|n| n.model.mid)
  }

  pub fn name(&self, mid: u16) -> Option<&'static str> {
    self.node(mid).map(|n| n.name)
  }

  fn can_evolve(&self, from: u16, to: u16) -> bool {
    self.node(from).is_some_and(|n| n.evolves_to.contains(&to))
  }

  pub fn spawn(&self, tid: u32, mid: u16, pos: Vec2, name: String) -> Option<Tank> {
    self.node(mid).map(|n| (n.spawn)(tid, pos, name))
  }

  pub fn spawn_root(&self, tid: u32, name: String) -> Option<Tank> {
    self.nodes.first().map(|n| (n.spawn)(tid, Vec2::ZERO, name))
  }

  pub fn spawn_from(&self, (from, to): (u16, u16), prev: &TankData) -> Option<Tank> {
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

    self.morph(to, prev)
  }

  pub fn morph(&self, to: u16, prev: &TankData) -> Option<Tank> {
    self.node(to).map(|n| (n.spawn_from)(prev))
  }
}

// evolve tree helper
pub use crate::entity::tank::factory::TankFactory;
#[macro_export]
macro_rules! __tanks {
  (
    $($from:ty => {
      level: $level:expr,
      to: [$($to:ty),* $(,)?]
    }),* $(,)?
  ) => {
    &[$(
      ModelNode {
        name: stringify!($from),
        model: &<$from as TankFactory>::MODEL,
        evolves_to: &[$(<$to as TankFactory>::MODEL.mid,)*],
        required_level: $level,
        spawn: <$from as TankFactory>::spawn,
        spawn_from: <$from as TankFactory>::spawn_from,
      },
    )*]
  };
}
pub use crate::__tanks as tanks;
