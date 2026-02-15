use super::{MAX_LEVEL, TankData, TankModule, TankStats, XP_PER_LEVEL, base::Entity};
use crate::types::{Id, Incr, Mass, ModelId, MouseInput, Xp};

pub use super::{Tank, cannon::CannonModel};
pub use crate::entity::base::module::mod_;
pub use crate::types::geo::{Angle, IPoly, RPoly, Vec2};
pub type ModuleSet = &'static [fn() -> Box<dyn TankModule>];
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

  pub modules: ModuleSet,
  pub cannons: &'static [CannonModel],
}
impl TankModel {
  pub fn create(&self, tid: Id, pos: Vec2, name: String, color: u32, xp: Xp) -> Tank {
    let level_idx = XP_PER_LEVEL.binary_search(&xp).map(|idx| idx + 1).unwrap_or_else(|idx| idx);
    let level = (level_idx as u8).clamp(1, MAX_LEVEL);
    let stat_points = level.saturating_sub(1);

    Tank {
      data: TankData {
        base: Entity {
          id: tid,
          pos,
          vel: Vec2::ZERO,
          angle: Angle::ZERO,
          mass: Mass::new(self.mass),
          color,
          health: self.max_health,
          max_health: Incr::new(self.max_health),
          damage: Incr::new(self.damage),
          bbox: self.bbox.clone(),
        },
        name,
        mid: self.mid,

        base_radius: self.bbox.radius,
        fov: Incr::new(self.fov),
        max_speed: Incr::new(self.max_speed),
        acceleration: Incr::new(self.acceleration),
        regen_speed: Incr::new(self.regen_speed),
        xp,
        level,
        stat_points,
        stats: TankStats::default(),
        kills: 0,

        cadence: Incr::new(self.cadence),
        cooldown1: 0.0,
        shot_mask: 0,

        i_dir: Vec2::ZERO,
        i_angle: Angle::ZERO,
        i_mouse: MouseInput {
          left: false,
          right: false,
          pos: Vec2::ZERO,
        },
        t_shoot: 0.0,
        t_invulnerable: 3.0,
        t_hit: 0.0,
      },
      modules: self.modules.iter().map(|m| m()).collect(),
      cannons: self.cannons.iter().map(|c| c.create()).collect(),
    }
  }
}

pub trait TankFactory {
  const MODEL: TankModel;

  fn spawn(tid: Id, pos: Vec2, name: String) -> Tank;

  fn spawn_from(prev: &TankData) -> Tank {
    let mut next = Self::MODEL.create(prev.id, prev.pos, prev.name.clone(), prev.color, prev.xp);

    next.xp = prev.xp;
    next.level = prev.level;
    next.stat_points = prev.stat_points;
    next.stats = prev.stats;
    next.kills = prev.kills;

    let prev_max = prev.base.max_health.actual().max(1.0);
    let health_ratio = (prev.base.health / prev_max).clamp(0.0, 1.0);
    next.base.health = (next.base.max_health.actual() * health_ratio).max(1.0);

    next.i_dir = prev.i_dir;
    next.i_angle = prev.i_angle;
    next.i_mouse = prev.i_mouse;
    next
  }
}
