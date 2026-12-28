use super::module::ModuleSet;
use super::{Entity, StatLevel, Tank, TankData, TankRequests, cannon::CannonModel, turret::TurretModel};
use crate::types::{Angle, Incr, MouseInput, Paint, RPoly, Tags, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ClassDef {
  pub name: &'static str,
  pub rgb: u32,
}

#[derive(Clone, Copy)]
pub struct TankTraits {
  pub ranked: bool,
  pub teams: bool,
  pub levels: bool,
  pub paint: Option<Paint>,
  pub tags: Tags,
  pub ghost: bool,
  pub rigid: bool,
}
impl TankTraits {
  const NPC: Self =
    Self { ranked: false, teams: false, levels: false, paint: None, tags: Tags::NONE, ghost: false, rigid: false };

  pub const PLAYABLE: Self = Self { ranked: true, teams: true, levels: true, ..Self::NPC };

  pub const GHOST: Self = Self { teams: true, ghost: true, ..Self::NPC };

  pub const fn special(paint: Paint) -> Self {
    Self { paint: Some(paint), ..Self::NPC }
  }

  pub const fn tagged(self, tags: Tags) -> Self {
    Self { tags: self.tags.with(tags), ..self }
  }

  pub const fn teamed(self) -> Self {
    Self { teams: true, ..self }
  }

  pub const fn rigid(self) -> Self {
    Self { rigid: true, ..self }
  }
}

#[derive(Clone, Copy)]
pub struct StatDef {
  pub id: u8,
  pub max: u8,
}

pub struct TankModel {
  pub mid: u16,
  pub class: Option<ClassDef>,
  pub traits: TankTraits,
  pub stats: &'static [StatDef],
  pub max_health: f32,
  pub body_damage: f32,
  pub bbox: RPoly,
  pub fov: f32,
  pub cadence: f32,

  pub speed: f32,
  pub absorb: f32,

  pub modules: ModuleSet,
  pub cannons: &'static [CannonModel],
  pub turrets: &'static [TurretModel],
}
impl TankModel {
  pub fn mounts(&self) -> impl Iterator<Item = (Option<u8>, &'static CannonModel)> {
    let body = self.cannons.iter().map(|c| (None, c));
    let turrets =
      self.turrets.iter().enumerate().flat_map(|(t, turret)| turret.cannons.iter().map(move |c| (Some(t as u8), c)));
    body.chain(turrets)
  }

  pub fn create(&self, tid: u32, pos: Vec2, name: String, xp: u32) -> Tank {
    use std::f32::consts::SQRT_2;

    let mut bbox = self.bbox.clone();
    match bbox.sides {
      Some(4) => bbox.radius = SQRT_2 * 32.5,
      Some(16) => bbox.radius = SQRT_2 * 25.0,
      _ => {}
    };
    let base_radius = bbox.radius;

    Tank {
      data: TankData {
        base: Entity {
          id: tid,
          serial: 0,
          pos,
          prev_pos: pos,
          vel: Vec2::ZERO,
          paint: self.traits.paint.unwrap_or_default(),
          health: self.max_health,
          max_health: Incr::new(self.max_health),
          damage: Incr::new(self.body_damage),
          bbox,
          absorb: self.absorb,
          push: 8.0,
        },
        name,
        mid: self.mid,
        traits: self.traits,
        team: None,

        base_radius,
        fov: Incr::new(self.fov),
        acceleration: Incr::new(self.speed * 2.55),
        xp,
        level: 1,
        stat_points: 0,
        stats: self.stats.iter().map(|s| StatLevel { id: s.id, value: 0, max: s.max }).collect(),
        kills: 0,

        cadence: Incr::new(self.cadence),
        cooldown1: 0.0,
        shot_mask: 0,
        turrets: self.turrets.iter().map(TurretModel::create).collect(),
        shot: self
          .cannons
          .iter()
          .find(|c| !c.secondary)
          .or(self.cannons.first())
          .map(|c| c.bullet.profile())
          .unwrap_or_default(),

        i_dir: Vec2::ZERO,
        i_angle: Angle::ZERO,
        i_aim: Vec2::ZERO,
        i_mouse: MouseInput { left: false, right: false, pos: Vec2::ZERO },
        i_auto: false,
        requests: TankRequests::default(),
        claimed: 0,

        last_hit_by: None,

        t_shoot: 0.0,
        t_invulnerable: 3.0,
        t_since_hit: f32::INFINITY,
        t_since_damage: f32::INFINITY,
      },
      modules: self.modules.iter().map(|m| m()).collect(),
      cannons: self.mounts().enumerate().map(|(i, (turret, c))| c.create(i as u8, turret)).collect(),
    }
  }
}

pub trait TankFactory {
  const MODEL: TankModel;

  fn spawn(tid: u32, pos: Vec2, name: String) -> Tank {
    Self::MODEL.create(tid, pos, name, 0)
  }

  fn spawn_from(prev: &TankData) -> Tank {
    let mut next = Self::MODEL.create(prev.id, prev.pos, prev.name.clone(), prev.xp);
    next.set_team(prev.team);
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
    next.i_auto = prev.i_auto;
    next.last_hit_by = prev.last_hit_by;
    next.t_since_hit = prev.t_since_hit;
    next.t_since_damage = prev.t_since_damage;
    next.t_invulnerable = prev.t_invulnerable;
    next.cooldown1 = prev.cooldown1.min(next.cadence.actual());
    next.shot_mask = prev.shot_mask;
    next
  }
}
