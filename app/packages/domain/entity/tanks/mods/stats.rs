use engine::meta::tank_module::*;
// =========================== //

pub struct HealthRegen {
  stat: Stat,
  t_regen: f32,
}
impl TankModule for HealthRegen {
  fn stat_id(&self) -> Option<u8> {
    Some(0)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.stat.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.stat.max)
  }

  fn stat_upgrade(&mut self) {
    self.stat.upgrade();
  }

  fn on_update(&mut self, tank: &mut TankData, σ: &Step, _: &Perception) -> ModuleAction {
    self.t_regen = (self.t_regen - σ.dt).max(0.0);

    let max_hp = tank.base.max_health.actual();

    if !tank.is_dead() && tank.base.health < max_hp {
      let base = max_hp * (4.0 * (self.stat.value() as f32) + 1.0) / 10000.0;
      let boost = if self.t_regen == 0.0 { max_hp / 250.0 } else { 0.0 };

      tank.base.health = (tank.base.health + σ.per_s(base + boost)).min(max_hp);
    }

    ModuleAction::Keep
  }

  fn on_hit(&mut self, tank: &mut TankData, _d: f32) {
    if !tank.is_dead() {
      self.t_regen = 30.0;
    }
  }
}
impl Default for HealthRegen {
  fn default() -> Self {
    Self { stat: Stat { value: 0, max: 7, scale: 1.0 }, t_regen: 0.0 }
  }
}

pub struct MaxHealth(pub Stat);
impl TankModule for MaxHealth {
  fn stat_id(&self) -> Option<u8> {
    Some(1)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.0.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.0.max)
  }

  fn stat_upgrade(&mut self) {
    self.0.upgrade();
  }

  fn on_update(&mut self, tank: &mut TankData, _σ: &Step, _: &Perception) -> ModuleAction {
    let prev = tank.base.max_health.actual();
    let level_bonus = 2.0 * (tank.level as f32 - 1.0);
    tank.base.max_health.set(tank.base.max_health.base() + level_bonus + self.0.value() as f32 * self.0.scale);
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
impl Default for MaxHealth {
  fn default() -> Self {
    Self(Stat { value: 0, max: 7, scale: 20.0 })
  }
}

pub struct BodyDamage(pub Stat);
impl TankModule for BodyDamage {
  fn stat_id(&self) -> Option<u8> {
    Some(2)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.0.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.0.max)
  }

  fn stat_upgrade(&mut self) {
    self.0.upgrade();
  }

  fn on_update(&mut self, tank: &mut TankData, _σ: &Step, _: &Perception) -> ModuleAction {
    self.0.apply_to(&mut tank.base.damage);
    ModuleAction::Keep
  }
}
impl Default for BodyDamage {
  fn default() -> Self {
    Self(Stat { value: 0, max: 7, scale: 1.0 })
  }
}

pub struct BulletSpeed(pub Stat);
impl TankModule for BulletSpeed {
  fn stat_id(&self) -> Option<u8> {
    Some(3)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.0.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.0.max)
  }

  fn stat_upgrade(&mut self) {
    self.0.upgrade();
  }

  fn pre_shoot(&self, _tank: &mut TankData, bullet: &mut BulletData) {
    self.0.scale(&mut bullet.speed);

    use rand::Rng;
    let random = rand::rng().random_range(0.0..1.0) * bullet.spread;
    let dir = bullet.base.vel.normalized();
    bullet.base.vel = dir * (bullet.speed.actual() + 30.0 - random);
  }
}
impl Default for BulletSpeed {
  fn default() -> Self {
    Self(Stat { value: 0, max: 7, scale: 0.15 })
  }
}

pub struct BulletPenetration(pub Stat);
impl TankModule for BulletPenetration {
  fn stat_id(&self) -> Option<u8> {
    Some(4)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.0.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.0.max)
  }

  fn stat_upgrade(&mut self) {
    self.0.upgrade();
  }

  fn pre_shoot(&self, _tank: &mut TankData, bullet: &mut BulletData) {
    self.0.scale(&mut bullet.max_health);
    bullet.health = bullet.max_health.actual();
  }
}
impl Default for BulletPenetration {
  fn default() -> Self {
    Self(Stat { value: 0, max: 7, scale: 0.75 })
  }
}

pub struct BulletDamage(pub Stat);
impl TankModule for BulletDamage {
  fn stat_id(&self) -> Option<u8> {
    Some(5)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.0.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.0.max)
  }

  fn stat_upgrade(&mut self) {
    self.0.upgrade();
  }

  fn pre_shoot(&self, _tank: &mut TankData, bullet: &mut BulletData) {
    self.0.scale(&mut bullet.damage);

    bullet.push = bullet.damage.actual() / 3.0 * bullet.absorb;
  }
}
impl Default for BulletDamage {
  fn default() -> Self {
    Self(Stat { value: 0, max: 7, scale: 0.43 })
  }
}

pub struct Reload(pub Stat);
impl TankModule for Reload {
  fn stat_id(&self) -> Option<u8> {
    Some(6)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.0.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.0.max)
  }

  fn stat_upgrade(&mut self) {
    self.0.upgrade();
  }

  fn on_update(&mut self, tank: &mut TankData, _σ: &Step, _: &Perception) -> ModuleAction {
    tank.cadence.set(tank.cadence.base() * self.0.scale.powi(self.0.value() as i32));
    ModuleAction::Keep
  }
}
impl Default for Reload {
  fn default() -> Self {
    Self(Stat { value: 0, max: 7, scale: 0.914 })
  }
}

pub struct MovementSpeed(pub Stat);
impl TankModule for MovementSpeed {
  fn stat_id(&self) -> Option<u8> {
    Some(7)
  }

  fn stat_get(&self) -> Option<u8> {
    Some(self.0.value())
  }

  fn stat_max(&self) -> Option<u8> {
    Some(self.0.max)
  }

  fn stat_upgrade(&mut self) {
    self.0.upgrade();
  }

  fn on_update(&mut self, tank: &mut TankData, _σ: &Step, _: &Perception) -> ModuleAction {
    let stat_mult = self.0.scale.powi(self.0.value() as i32);
    let level_div = 1.015_f32.powi(tank.level as i32 - 1);
    tank.acceleration.set(tank.acceleration.base() * stat_mult / level_div);
    ModuleAction::Keep
  }
}
impl Default for MovementSpeed {
  fn default() -> Self {
    Self(Stat { value: 0, max: 7, scale: 1.07 })
  }
}
