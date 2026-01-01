use super::base::{BoundingBox, Entity, Increaseable};
use super::{CloneBehavior, MAX_LEVEL, Tank, TankData, TankStats, XP_PER_LEVEL, cannon::CannonModel};
use crate::types::{Id, InvMass, Vec2, Xp};

pub struct TankModel {
  pub mass: f32,
  pub max_health: f32,
  pub damage: f32,
  pub bbox: BoundingBox,
  pub initial_fov: f32,

  pub behaviors: &'static [&'static dyn CloneBehavior],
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
          mass: InvMass::new(self.mass),
          color,
          health: self.max_health,
          max_health: Increaseable::new(self.max_health),
          damage: Increaseable::new(self.damage),
          bbox: self.bbox.clone(),
        },
        name,
        kind: 0,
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
      behaviors: self.behaviors.iter().map(|b| b.boxed()).collect(),
      cannons: self.cannons.iter().map(|c| c.create()).collect(),
    }
  }
}

pub trait TankFactory {
  const MODEL: TankModel;

  type Params;
  fn new(params: Self::Params) -> Self;
}
