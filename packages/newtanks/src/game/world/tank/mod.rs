use super::stat_scale;
use crate::{Id, Rect};
use crate::{InvMass, Radius, Vec2};

//
mod behavior;
use behavior::{Behavior, BehaviorAction, WasKilled};

//
mod tanks;

use super::bullet;
use super::cannon;

const BASE_MAX_HEALTH: f32 = 100.0;
const BASE_HEALTH_REGEN: f32 = 2.0; // per second
const BASE_BODY_DAMAGE: f32 = 10.0;

// level/XP
const MAX_LEVEL: u32 = 50;
const XP_PER_LEVEL: [u32; MAX_LEVEL as usize] = [
  0, 30, 91, 174, 276, 394, 527, 675, 836, 1009, 1194, 1391, 1599, 1817, 2046, 2285, 2533, 2792, 3059, 3335, 3621,
  3914, 4217, 4528, 4847, 5174, 5509, 5852, 6203, 6561, 6927, 7300, 7680, 8068, 8462, 8864, 9273, 9688, 10111, 10540,
  10975, 11418, 11866, 12322, 12783, 13251, 13726, 14206, 14693, 15186,
];

// formula
// (() => {
//   const max = 50;
//   const xp = [];
//
//   for (let lvl = 1; lvl <= max; lvl++) {
//    if (lvl === 1) xp.push(0);
//    else xp.push(Math.round(30 * Math.pow(lvl - 1, 1.6)));
//   }
//
//   console.log(xp);
//   return xp;
// })();

#[derive(Clone, Copy)]
#[repr(u32)]
#[allow(dead_code)]
enum TankColor {
  Red = 0xF45B5D,
  Green = 0x63D471,
  Blue = 0x5F79F2,
  Yellow = 0xFFD93D,
  Purple = 0xA56CF2,
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub enum TankFov {
  Nearest,
  Near,
  Mid,
  Far,
  Furthest,
}
impl TankFov {
  pub fn scale(&self) -> f32 {
    match self {
      Self::Nearest => 1.1,
      Self::Near => 1.0,
      Self::Mid => 0.9,
      Self::Far => 0.8,
      Self::Furthest => 0.7,
    }
  }
  pub fn multiplier(&self) -> f32 {
    match self {
      Self::Nearest => 1.2,
      Self::Near => 1.0,
      Self::Mid => 0.8,
      Self::Far => 0.6,
      Self::Furthest => 0.4,
    }
  }
}

#[derive(Default)]
pub struct TankStats {
  pub health_regen: u8,
  pub max_health: u8,
  pub body_damage: u8,
  pub bullet_speed: u8,
  pub bullet_penetration: u8,
  pub bullet_damage: u8,
  pub reload: u8,
  pub movement_speed: u8,
}

#[derive(Default)]
pub struct TankData {
  pub id: Id,
  pub name: String,
  pub pos: Vec2,
  pub vel: Vec2,
  pub imass: InvMass,
  pub angle: f32,
  pub base_radius: f32,
  pub radius: Radius,
  pub color: u32,
  pub base_fov: f32,
  pub fov: f32,

  pub health: f32,
  pub max_health: f32,
  pub regen_delay: f32,

  pub level: u32,
  pub xp: u32,
  pub stat_points: u8,
  pub stats: TankStats,
  pub kills: u32,

  // input
  pub input: Vec2,
  pub target_angle: f32,
  pub shooting: bool,

  // timers
  pub shoot_cooldown: f32,
  pub invulnerable_timer: f32,
  pub body_damage_cooldown: f32,
}
impl TankData {
  #[allow(clippy::too_many_arguments)]
  pub fn new(
    id: Id,
    name: String,
    pos: Vec2,
    mass: f32,
    radius: Radius,
    color: u32,
    fov: f32,
    health: f32,
    xp: u32,
  ) -> Self {
    let level = xp;
    Self {
      id,
      name,
      pos,
      imass: InvMass::new(mass),
      base_radius: radius,
      radius,
      color,
      base_fov: fov,
      fov,
      health,
      max_health: health,
      level,
      xp,
      invulnerable_timer: 3.0,
      ..Default::default()
    }
  }

  pub fn update_cooldowns(&mut self, dt: f32) {
    self.shoot_cooldown = (self.shoot_cooldown - dt).max(0.0);
    self.invulnerable_timer = (self.invulnerable_timer - dt).max(0.0);
    self.regen_delay = (self.regen_delay - dt).max(0.0);
    self.body_damage_cooldown = (self.body_damage_cooldown - dt).max(0.0);
  }

  pub fn set_input(&mut self, new_pos: Vec2, target_angle: f32, shooting: bool) {
    self.input = new_pos.normalized();
    self.target_angle = target_angle;
    self.shooting = shooting;
  }

  pub fn add_xp(&mut self, xp: u32) {
    self.xp += xp;

    // level up
    while self.level < MAX_LEVEL && self.xp >= XP_PER_LEVEL[self.level as usize] {
      self.level += 1;
      self.stat_points += 1;
    }
  }
}

// impl Default for TankData {
//   fn default() -> Self {}
// }

type Behaviors = Vec<Box<dyn Behavior>>;

pub struct Tank {
  pub data: TankData,
  behaviors: Behaviors,
  cannons: Vec<cannon::Cannon>,
}
impl Tank {
  pub fn new(data: TankData) -> Self {
    Self {
      data,
      behaviors: Vec::default(),
      cannons: Vec::default(),
    }
  }

  pub fn add_behavior<B: Behavior + Sync + 'static>(&mut self, b: B) {
    self.behaviors.push(Box::new(b));
  }

  pub fn add_cannon(&mut self, c: cannon::Cannon) {
    self.cannons.push(c);
  }

  pub fn update(&mut self, dt: f32, bounds: &Rect) {
    self.data.update_cooldowns(dt);

    // stats
    self.data.max_health = stat_scale(BASE_MAX_HEALTH, self.data.stats.max_health, 2.0);
    let health_regen = stat_scale(BASE_HEALTH_REGEN, self.data.stats.health_regen, 3.0);

    // health regen
    if self.data.health < self.data.max_health && self.data.regen_delay <= 0.0 {
      self.data.health = (self.data.health + health_regen * dt).min(self.data.max_health);
    }

    // custom behaviors
    self.behaviors.retain(|b| match b.on_update(&mut self.data, dt) {
      BehaviorAction::Keep => true,
      BehaviorAction::Remove => false,
    });

    self.data.pos = bounds.clamp_circle(self.data.pos, self.data.radius);

    self.data.angle = self.data.target_angle;

    for c in &mut self.cannons {
      c.update(dt);
    }
  }

  pub fn shoot(&mut self) -> Vec<bullet::Bullet> {
    if !self.data.shooting {
      return vec![];
    }
    let mut out = Vec::new();

    for c in &mut self.cannons {
      let bullets = c.try_fire(&mut self.data);
      out.extend(bullets);
    }
    out
  }

  pub fn take_damage(&mut self, damage: f32) -> WasKilled {
    for b in &mut self.behaviors {
      let was_killed = b.on_damage(&mut self.data, damage);
      if was_killed {
        return was_killed;
      }
    }
    false
  }

  pub fn get_body_damage(&self) -> f32 {
    stat_scale(BASE_BODY_DAMAGE, self.data.stats.body_damage, 1.5)
  }

  pub fn can_body_damage(&self) -> bool {
    if let Some(b) = self.behaviors.first() {
      return b.can_body_damage(&self.data);
    }
    false
  }

  pub fn apply_body_damage_cooldown(&mut self) {
    self.data.body_damage_cooldown = 0.1;
  }

  pub fn upgrade_stat(&mut self, stat_index: u8) -> bool {
    if self.data.stat_points == 0 {
      return false;
    }

    let stat = match stat_index {
      0 => &mut self.data.stats.health_regen,
      1 => &mut self.data.stats.max_health,
      2 => &mut self.data.stats.body_damage,
      3 => &mut self.data.stats.bullet_speed,
      4 => &mut self.data.stats.bullet_penetration,
      5 => &mut self.data.stats.bullet_damage,
      6 => &mut self.data.stats.reload,
      7 => &mut self.data.stats.movement_speed,
      _ => return false,
    };

    if *stat >= 7 {
      return false;
    }

    *stat += 1;
    self.data.stat_points -= 1;
    true
  }
}
