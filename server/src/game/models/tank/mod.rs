use crate::game::Vec2;
use std::sync::Arc;

use super::bullet;
use super::cannon;

mod arenacloser_tank;
mod basic_tank;

// = CONSTANTS

// TankData
const BASE_SPEED: f32 = 224.0;

const BASE_MAX_HEALTH: f32 = 100.0;
const BASE_HEALTH_REGEN: f32 = 2.0; // per second
const BASE_BODY_DAMAGE: f32 = 14.0;

const BASE_RELOAD: f32 = 0.6; // seconds between shots
const BASE_RECOIL: f32 = 50.0; // recoil force when shooting

const BASE_BULLET_RADIUS: f32 = 12.0;

const STAT_MULTIPLIER: f32 = 0.1; // 10% per stat point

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

//= TANK (PLAYER)

#[derive(Clone)]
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

#[derive(Clone)]
pub struct TankData {
  pub id: u32,
  pub name: String,
  pub pos: Vec2,
  pub vel: Vec2,
  pub angle: f32,
  pub base_radius: f32,
  pub radius: f32,
  pub color: u32,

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
  pub fn update_timers(&mut self, dt: f32) {
    self.shoot_cooldown = (self.shoot_cooldown - dt).max(0.0);
    self.invulnerable_timer = (self.invulnerable_timer - dt).max(0.0);
    self.regen_delay = (self.regen_delay - dt).max(0.0);
    self.body_damage_cooldown = (self.body_damage_cooldown - dt).max(0.0);
  }

  pub fn set_input(&mut self, new_pos: Vec2, target_angle: f32, shooting: bool) {
    // normalize
    // TODO: normalize() in a Vec2 type
    let len = (new_pos.x * new_pos.x + new_pos.y * new_pos.y).sqrt();
    if len > 0.0 {
      self.input.x = new_pos.x / len;
      self.input.y = new_pos.y / len;
    } else {
      self.input.x = 0.0;
      self.input.y = 0.0;
    }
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

pub trait TankMovement: Send + Sync {
  fn update(&self, tank: &mut TankData, dt: f32);
}

pub struct BasicMovement;
impl TankMovement for BasicMovement {
  fn update(&self, tank: &mut TankData, dt: f32) {
    let speed = BASE_SPEED * (1.0 + tank.stats.movement_speed as f32 * STAT_MULTIPLIER);
    let acceleration = 600.0 * (1.0 + tank.stats.movement_speed as f32 * STAT_MULTIPLIER);
    let friction = 2.0;

    // acceleration
    tank.vel.x += tank.input.x * acceleration * dt;
    tank.vel.y += tank.input.y * acceleration * dt;

    // friction
    tank.vel.x *= 1.0 / (1.0 + friction * dt);
    tank.vel.y *= 1.0 / (1.0 + friction * dt);

    // clamp vel to max speed
    let vel_len = (tank.vel.x * tank.vel.x + tank.vel.y * tank.vel.y).sqrt();
    if vel_len > speed {
      tank.vel.x = tank.vel.x / vel_len * speed;
      tank.vel.y = tank.vel.y / vel_len * speed;
    }

    // apply
    tank.pos.x += tank.vel.x * dt;
    tank.pos.y += tank.vel.y * dt;
  }
}

#[derive(Clone)]
pub struct Tank {
  pub data: TankData,
  pub movement: Arc<dyn TankMovement>,
  pub cannons: Vec<cannon::Cannon>,
  pub grow_on_lvl: bool,
}
impl Tank {
  pub fn update(&mut self, dt: f32, world_size: f32) {
    self.data.update_timers(dt);

    // stats
    self.data.max_health = BASE_MAX_HEALTH * (1.0 + self.data.stats.max_health as f32 * STAT_MULTIPLIER * 2.0);
    let health_regen = BASE_HEALTH_REGEN * (1.0 + self.data.stats.health_regen as f32 * STAT_MULTIPLIER * 3.0);

    // health regen
    if self.data.health < self.data.max_health && self.data.regen_delay <= 0.0 {
      self.data.health = (self.data.health + health_regen * dt).min(self.data.max_health);
    }

    self.movement.update(&mut self.data, dt);

    self.data.pos.x = self.data.pos.x.clamp(self.data.radius, world_size - self.data.radius);
    self.data.pos.y = self.data.pos.y.clamp(self.data.radius, world_size - self.data.radius);

    self.data.angle = self.data.target_angle;

    if self.grow_on_lvl {
      self.data.radius = self.data.base_radius + (self.data.level as f32 - 1.0) * 0.5;
    }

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
      let bullets = c.try_fire(
        self.data.id,
        self.data.pos,
        self.data.vel,
        self.data.angle,
        self.data.color,
        self.data.stats.bullet_speed,
        self.data.stats.bullet_damage,
        self.data.stats.bullet_penetration,
      );

      for bullet in &bullets {
        let bullet_dir = bullet.data.vel.normalized();
        self.data.vel.x -= bullet_dir.x * BASE_RECOIL;
        self.data.vel.y -= bullet_dir.y * BASE_RECOIL;
      }

      out.extend(bullets);
    }
    out
  }

  pub fn take_damage(&mut self, damage: f32, from_player: bool) -> bool {
    if self.data.health <= 0.0 {
      return false;
    }

    if self.data.invulnerable_timer > 0.0 && from_player {
      return false;
    }

    self.data.health -= damage;
    self.data.health = self.data.health.max(0.0);
    self.data.regen_delay = 4.0;
    self.data.health <= 0.0
  }

  pub fn get_body_damage(&self) -> f32 {
    BASE_BODY_DAMAGE * (1.0 + self.data.stats.body_damage as f32 * STAT_MULTIPLIER * 1.5)
  }

  pub fn can_body_damage(&self) -> bool {
    self.data.body_damage_cooldown <= 0.0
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
