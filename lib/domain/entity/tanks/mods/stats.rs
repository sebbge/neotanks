use engine::meta::tank_module::*;
// =========================== //

pub mod stat {
  pub const REGEN: u8 = 0;
  pub const HEALTH: u8 = 1;
  pub const BODY: u8 = 2;
  pub const BULLET_SPEED: u8 = 3;
  pub const PENETRATION: u8 = 4;
  pub const DAMAGE: u8 = 5;
  pub const RELOAD: u8 = 6;
  pub const SPEED: u8 = 7;
}

#[derive(Default)]
pub struct HealthRegen;
impl HealthRegen {
  const BASE: f32 = 0.02;
  const PER_POINT: f32 = 0.02;
}
impl TankModule for HealthRegen {
  fn on_update(&mut self, tank: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    let max_hp = tank.base.max_health.actual();
    if tank.t_since_damage < σ.rules.regen_delay || tank.is_dead() || tank.base.health >= max_hp {
      return ModuleAction::Keep;
    }

    let per_second = Self::BASE + tank.stat(stat::REGEN) as f32 * Self::PER_POINT;
    tank.base.health = (tank.base.health + max_hp * per_second * σ.dt).min(max_hp);
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct MaxHealth;
impl MaxHealth {
  const PER_LEVEL: f32 = 2.0;
  const PER_POINT: f32 = 20.0;
}
impl TankModule for MaxHealth {
  fn on_update(&mut self, tank: &mut TankData, _ctx: &mut Ctx) -> ModuleAction {
    let prev = tank.base.max_health.actual();
    let level_bonus = Self::PER_LEVEL * (tank.level as f32 - 1.0);
    let stat_bonus = tank.stat(stat::HEALTH) as f32 * Self::PER_POINT;
    tank.base.max_health.set(tank.base.max_health.base() + level_bonus + stat_bonus);
    let next = tank.base.max_health.actual();
    if next != prev && prev > 0.0 {
      if tank.base.health >= prev {
        tank.base.health = next;
      } else {
        tank.base.health *= next / prev;
      }
    }
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct BodyDamage;
impl BodyDamage {
  const PER_POINT: f32 = 1.0;
}
impl TankModule for BodyDamage {
  fn on_update(&mut self, tank: &mut TankData, _ctx: &mut Ctx) -> ModuleAction {
    let bonus = tank.stat(stat::BODY) as f32 * Self::PER_POINT;
    tank.base.damage.set(tank.base.damage.base() + bonus);
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct BulletSpeed;
impl BulletSpeed {
  const PER_POINT: f32 = 0.15;
}
impl TankModule for BulletSpeed {
  fn pre_shoot(&mut self, tank: &mut TankData, bullet: &mut BulletData) {
    bullet.speed.grow(tank.stat(stat::BULLET_SPEED), Self::PER_POINT);
    bullet.launch();
  }
}

#[derive(Default)]
pub struct BulletPenetration;
impl BulletPenetration {
  const PER_POINT: f32 = 0.75;
}
impl TankModule for BulletPenetration {
  fn pre_shoot(&mut self, tank: &mut TankData, bullet: &mut BulletData) {
    bullet.max_health.grow(tank.stat(stat::PENETRATION), Self::PER_POINT);
    bullet.health = bullet.max_health.actual();
  }
}

#[derive(Default)]
pub struct BulletDamage;
impl BulletDamage {
  const PER_POINT: f32 = 0.43;
}
impl TankModule for BulletDamage {
  fn pre_shoot(&mut self, tank: &mut TankData, bullet: &mut BulletData) {
    bullet.damage.grow(tank.stat(stat::DAMAGE), Self::PER_POINT);

    bullet.push = bullet.damage.actual() / 3.0 * bullet.absorb;
  }
}

#[derive(Default)]
pub struct Reload;
impl Reload {
  const PER_POINT: f32 = 0.914;
}
impl TankModule for Reload {
  fn on_update(&mut self, tank: &mut TankData, _ctx: &mut Ctx) -> ModuleAction {
    let level = tank.stat(stat::RELOAD) as i32;
    tank.cadence.set(tank.cadence.base() * Self::PER_POINT.powi(level));
    ModuleAction::Keep
  }
}

#[derive(Default)]
pub struct MovementSpeed;
impl MovementSpeed {
  const PER_POINT: f32 = 1.07;
}
impl TankModule for MovementSpeed {
  fn on_update(&mut self, tank: &mut TankData, ctx: &mut Ctx) -> ModuleAction {
    let stat_mult = Self::PER_POINT.powi(tank.stat(stat::SPEED) as i32);
    tank.acceleration.set(tank.acceleration.base() * stat_mult / ctx.σ.rules.slowdown(tank.level));
    ModuleAction::Keep
  }
}
