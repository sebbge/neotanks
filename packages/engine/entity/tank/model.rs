use super::{
  Behavior, MAX_LEVEL, Tank, TankData, TankStats, XP_PER_LEVEL,
  base::{Entity, Increaseable},
  cannon::{CannonModel, CannonRenDef},
};
use crate::types::{
  Id, Mass, ModelId, MouseInput, Xp,
  geo::{Angle, RPoly, Vec2},
};

pub struct TankModel {
  pub mid: ModelId,
  pub mass: f32,
  pub max_health: f32,
  pub damage: f32,
  pub bbox: RPoly,
  pub fov: f32,
  pub cadence: f32,

  pub max_speed: f32,
  pub acceleration: f32,
  pub regen_speed: f32,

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
        mid: self.mid,

        base_radius: self.bbox.radius,
        fov: Increaseable::new(self.fov),
        max_speed: Increaseable::new(self.max_speed),
        acceleration: Increaseable::new(self.acceleration),
        regen_speed: Increaseable::new(self.regen_speed),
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
        i_mouse: MouseInput {
          left: false,
          right: false,
          pos: Vec2::ZERO,
        },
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
  const ID: ModelId;
  const MODEL: TankModel;

  fn spawn(id: Id, pos: Vec2, name: String) -> Tank;

  fn spawn_from(prev: &TankData) -> Tank {
    let mut next = Self::MODEL.create(prev.id, prev.pos, prev.name.clone(), prev.color, prev.xp);

    next.xp = prev.xp;
    next.level = prev.level;
    next.stat_points = prev.stat_points;
    next.stats = prev.stats.clone();
    next.kills = prev.kills;

    let prev_max = prev.base.max_health.actual().max(1.0);
    let health_ratio = (prev.base.health / prev_max).clamp(0.0, 1.0);
    next.base.health = (next.base.max_health.actual() * health_ratio).max(1.0);

    next.i_dir = prev.i_dir;
    next.i_angle = prev.i_angle;
    next.i_mouse = prev.i_mouse.clone();
    next
  }
}

#[derive(Clone)]
pub struct Evolution {
  pub mid: ModelId,
  pub level: u32,
}

pub struct TankRenDef {
  pub mid: ModelId,
  pub to: Vec<Evolution>,
  pub bbox: RPoly,
  pub cannons: Vec<CannonRenDef>,
}
