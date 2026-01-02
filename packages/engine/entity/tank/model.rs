use super::base::{BoundingBox, Entity, Increaseable};
use super::cannon::{CannonModel, CannonRenDef};
use super::{Behavior, MAX_LEVEL, Tank, TankData, TankStats, XP_PER_LEVEL};
use crate::types::{Angle, Id, Mass, Vec2, Xp};

pub struct TankModel {
  pub mid: u16,
  pub from_mid: Option<&'static [u16]>,

  pub mass: f32,
  pub max_health: f32,
  pub damage: f32,
  pub bbox: BoundingBox,
  pub initial_fov: f32,
  pub cadence: f32,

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
          angle: Angle::ZERO,
          mass: Mass::new(self.mass),
          color,
          health: self.max_health,
          max_health: Increaseable::new(self.max_health),
          damage: Increaseable::new(self.damage),
          bbox: self.bbox.clone(),
        },
        name,
        model: self.mid,

        base_radius: self.bbox.radius,
        base_fov: self.initial_fov,
        fov: self.initial_fov,
        xp,
        level,
        stat_points,
        stats: TankStats::default(),
        kills: 0,

        cadence: Increaseable::new(self.cadence),
        cooldown1: 0.0,
        shot_mask: 0,

        i_dir: Vec2::ZERO,
        i_angle: Angle::ZERO,
        i_shooting: false,
        t_regen: 0.0,
        t_shoot: 0.0,
        t_invulnerable: 3.0,
        t_damage: 0.0,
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
  fn render_def() -> TankRenDef {
    Self::MODEL.render_def()
  }
}

pub struct TankRenDef {
  pub id: u16,
  pub from_mid: Option<Vec<u16>>,
  pub bbox: BoundingBox,
  pub cannons: Vec<CannonRenDef>,
}
impl TankModel {
  pub fn render_def(&self) -> TankRenDef {
    TankRenDef {
      id: self.mid,
      from_mid: self.from_mid.map(|f| f.to_vec()),
      bbox: self.bbox.clone(),
      cannons: self.cannons.iter().map(|c| c.render_ref(self.bbox.radius)).collect(),
    }
  }
}
