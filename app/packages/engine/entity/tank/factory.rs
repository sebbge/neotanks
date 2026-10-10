use super::{Entity, MAX_LEVEL, Tank, TankData, TankModule, XP_PER_LEVEL, cannon::CannonModel};
use crate::types::{Angle, Incr, MouseInput, RPoly, Vec2};

pub type ModuleSet = &'static [fn() -> Box<dyn TankModule>];
pub struct TankModel {
  pub mid: u16,
  pub max_health: f32,
  pub bbox: RPoly,
  pub fov: f32,
  pub cadence: f32,

  pub speed: f32,

  pub modules: ModuleSet,
  pub cannons: &'static [CannonModel],
}
impl TankModel {
  pub fn create(&self, tid: u32, pos: Vec2, name: String, color: u32, xp: u32) -> Tank {
    let level_idx = XP_PER_LEVEL.binary_search(&xp).map(|idx| idx + 1).unwrap_or_else(|idx| idx);
    let level = (level_idx as u8).clamp(1, MAX_LEVEL);
    let stat_points = level.saturating_sub(1);

    use std::f32::consts::SQRT_2;

    let mut bbox = self.bbox.clone();
    match bbox.sides {
      Some(4) => bbox.radius = SQRT_2 * 32.5,
      Some(16) => bbox.radius = SQRT_2 * 25.0,
      _ => {}
    };

    Tank {
      data: TankData {
        base: Entity {
          id: tid,
          serial: 0,
          pos,
          prev_pos: pos,
          vel: Vec2::ZERO,
          color,
          health: self.max_health,
          max_health: Incr::new(self.max_health),
          damage: Incr::new(5.0),
          bbox,
          absorb: 1.0,
          push: 8.0,
        },
        name,
        mid: self.mid,

        base_radius: self.bbox.radius,
        fov: Incr::new(self.fov),
        max_speed: Incr::new(self.speed * 25.5),
        acceleration: Incr::new(self.speed * 2.55),
        xp,
        level,
        stat_points,
        kills: 0,

        cadence: Incr::new(self.cadence),
        cooldown1: 0.0,
        shot_mask: 0,

        i_dir: Vec2::ZERO,
        i_angle: Angle::ZERO,
        i_aim: Vec2::ZERO,
        i_mouse: MouseInput { left: false, right: false, pos: Vec2::ZERO },
        t_shoot: 0.0,
        t_invulnerable: 3.0,
      },
      modules: self.modules.iter().map(|m| m()).collect(),
      cannons: self.cannons.iter().map(|c| c.create()).collect(),
    }
  }
}

pub trait TankFactory {
  const MODEL: TankModel;

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank;

  fn spawn_from(prev: &TankData) -> Tank {
    let mut next = Self::MODEL.create(prev.id, prev.pos, prev.name.clone(), prev.color, prev.xp);
    next.base.serial = prev.base.serial;
    next.base.prev_pos = prev.base.prev_pos;
    next.base.vel = prev.base.vel;

    next.xp = prev.xp;
    next.level = prev.level;
    next.stat_points = prev.stat_points;
    next.kills = prev.kills;

    let prev_max = prev.base.max_health.actual().max(1.0);
    let health_ratio = (prev.base.health / prev_max).clamp(0.0, 1.0);
    next.base.health = (next.base.max_health.actual() * health_ratio).max(1.0);

    next.i_dir = prev.i_dir;
    next.i_angle = prev.i_angle;
    next.i_aim = prev.i_aim;
    next.i_mouse = prev.i_mouse;
    next
  }
}
