use super::base::{BoundingBox, Entity, Increaseable};
use super::cannon::{CannonModel, CannonRenDef};
use super::{Behavior, MAX_LEVEL, Tank, TankData, TankStats, XP_PER_LEVEL};
use crate::types::{Id, Mass, Vec2, Xp};

pub struct TankModel {
  pub model_id: u16,
  pub mass: f32,
  pub max_health: f32,
  pub damage: f32,
  pub bbox: BoundingBox,
  pub initial_fov: f32,

  pub behaviors: &'static [&'static dyn Behavior],
  pub cannons: &'static [CannonModel],
}
impl TankModel {
  pub fn create(&self, id: Id, pos: Vec2, name: String, color: u32, xp: Xp) -> Tank {
    let level_idx = XP_PER_LEVEL.binary_search(&xp).map(|idx| idx + 1).unwrap_or_else(|idx| idx);
    let level = (level_idx as u8).clamp(1, MAX_LEVEL);
    let stat_points = level.saturating_sub(1);

    Tank {
      data: TankData {
        base: Entity {
          id,
          pos,
          vel: Vec2::ZERO,
          angle: 0.0,
          mass: Mass::new(self.mass),
          color,
          health: self.max_health,
          max_health: Increaseable::new(self.max_health),
          damage: Increaseable::new(self.damage),
          bbox: self.bbox.clone(),
        },
        name,
        model: self.model_id,

        base_radius: self.bbox.radius,
        base_fov: self.initial_fov,
        fov: self.initial_fov,
        xp,
        level,
        stat_points,
        stats: TankStats::default(),
        kills: 0,
        input: Vec2::ZERO,
        target_angle: 0.0,
        shooting: false,
        regen_delay: 0.0,
        shoot_cooldown: 0.0,
        invulnerable_timer: 3.0,
        body_damage_cooldown: 0.0,
      },
      behaviors: self.behaviors.to_vec(),
      cannons: self.cannons.iter().map(|c| c.create()).collect(),
    }
  }
}

pub trait TankFactory {
  const MODEL: TankModel;

  type Params;
  fn new(params: Self::Params) -> Self;
  fn render_ref() -> TankRenDef {
    Self::MODEL.render_ref()
  }
}

pub struct TankRenDef {
  pub id: u16,
  pub bbox: BoundingBox,
  pub cannons: Vec<CannonRenDef>,
}
impl TankModel {
  pub fn render_ref(&self) -> TankRenDef {
    TankRenDef {
      id: self.model_id,
      bbox: self.bbox.clone(),
      cannons: self.cannons.iter().map(|c| c.render_ref()).collect(),
    }
  }
}
