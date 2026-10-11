use super::{Bullet, BulletData, BulletModule, ShotProfile, Slot};
use crate::entity::{
  Entity,
  shape::ShapeData,
  tank::{TankData, cannon::Cannon},
};
use crate::types::{Angle, Incr, Paint, RPoly, Tags, Vec2};

pub type BulletModules = &'static [fn() -> Box<dyn BulletModule>];

pub struct Claim {
  pub speed: f32,
  pub max: u16,
  pub modules: BulletModules,
}
impl Claim {
  pub fn create(&self, shape: &ShapeData, tank: &TankData, id: u32) -> Bullet {
    use crate::entity::{CollideWith, Shape, Tank};
    let contact = <Tank as CollideWith<Shape>>::PAIR_DMG_FACTOR / <Bullet as CollideWith<Tank>>::PAIR_DMG_FACTOR;
    let base = &shape.base;
    let data = BulletData {
      base: Entity {
        id,
        serial: 0,
        bbox: base.bbox.clone(),
        push: base.push,
        absorb: base.absorb,
        pos: base.pos,
        prev_pos: base.prev_pos,
        vel: base.vel,
        paint: tank.paint,
        health: base.health,
        max_health: Incr::new(base.max_health.actual()),
        damage: Incr::new(base.damage.actual() * contact),
      },
      owner_id: tank.id,
      team: tank.team,
      weak: false,
      tags: Tags::NONE,
      speed: Incr::new(self.speed),
      dir: base.vel.normalized(),
      spread: 0.0,
      kickback: 0.0,
      angle: shape.angle,
      slot: Some(Slot::Claimed),
      owner_mid: tank.mid,
      age: 0.0,
      max_age: f32::INFINITY,
    };
    Bullet::assemble(data, self.modules)
  }
}

pub struct BulletModel {
  pub bbox: RPoly,
  pub health: f32,
  pub speed: f32,
  pub damage: f32,
  pub lifetime: f32,
  pub absorb: f32,
  pub weak: bool,
  pub paint: Option<Paint>,
  pub modules: BulletModules,
}
impl BulletModel {
  const SPEED_SCALE: f32 = 20.0;
  const DAMAGE_SCALE: f32 = 7.0;
  const HEALTH_SCALE: f32 = 2.0;
  const LIFETIME_SCALE: f32 = 3.0;
  const PUSH_SCALE: f32 = 7.0 / 3.0;
  const KICKBACK_SCALE: f32 = 2.0;
  pub(super) const BURST: f32 = 30.0;

  pub fn profile(&self) -> ShotProfile {
    let speed = self.speed * Self::SPEED_SCALE;
    ShotProfile {
      initial_speed: speed + Self::BURST,
      speed,
      damage: self.damage * Self::DAMAGE_SCALE,
      health: self.health * Self::HEALTH_SCALE,
      max_age: self.lifetime * Self::LIFETIME_SCALE,
    }
  }

  pub fn create(&self, tank: &TankData, cannon: &Cannon, id: u32, pos: Vec2, dir: Vec2) -> Bullet {
    let mut bbox = self.bbox.clone();
    bbox.radius *= cannon.mount.bbox.half_width() * tank.scale();

    let push = Self::PUSH_SCALE * self.damage * self.absorb;
    let shot = self.profile();

    let mut data = BulletData {
      base: Entity {
        id,
        serial: 0,
        bbox,
        push,
        absorb: self.absorb,
        pos,
        prev_pos: pos,
        vel: Vec2::ZERO,

        paint: self.paint.unwrap_or(tank.paint),
        health: shot.health,
        max_health: Incr::new(shot.health),
        damage: Incr::new(shot.damage),
      },
      owner_id: tank.id,
      team: tank.team,
      weak: self.weak,
      tags: Tags::NONE,
      speed: Incr::new(shot.speed),
      dir,
      spread: cannon.barrel.spread,
      kickback: cannon.barrel.kickback * Self::KICKBACK_SCALE,
      angle: Angle::radians(dir.angle()),

      slot: cannon.barrel.max_alive_bullets.map(|_| Slot::Cannon(cannon.index)),
      owner_mid: tank.mid,

      age: 0.0,
      max_age: shot.max_age,
    };
    data.launch();
    Bullet::assemble(data, self.modules)
  }
}

impl Bullet {
  fn assemble(mut data: BulletData, modules: BulletModules) -> Self {
    let mut modules: Vec<_> = modules.iter().map(|m| m()).collect();
    for m in &mut modules {
      m.on_create(&mut data);
    }
    Self { data, modules }
  }
}

pub trait BulletFactory {
  const MODEL: BulletModel;

  fn spawn(tid: u32, pos: Vec2, name: String) -> Bullet;
}
