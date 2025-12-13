use super::bullet::Bullet;
use crate::game::Vec2;
use rand::Rng;

// = CONSTANTS

// tank
const BASE_SPEED: f32 = 224.0;

const BASE_MAX_HEALTH: f32 = 100.0;
const BASE_HEALTH_REGEN: f32 = 1.0; // per second
const BASE_BODY_DAMAGE: f32 = 20.0;
const BASE_BULLET_SPEED: f32 = 300.0;
const BASE_BULLET_DAMAGE: f32 = 10.0;
const BASE_BULLET_PENETRATION: f32 = 1.0;
const BASE_BULLET_SPREAD: f32 = 0.1;

const BASE_RELOAD: f32 = 0.6; // seconds between shots
const BASE_RECOIL: f32 = 50.0; // recoil force when shooting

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

#[derive(Debug, Clone, Copy, Default)]
pub struct TankStats {
  // all 0-7
  pub health_regen: u8,
  pub max_health: u8,
  pub body_damage: u8,
  pub bullet_speed: u8,
  pub bullet_penetration: u8,
  pub bullet_damage: u8,
  pub reload: u8,
  pub movement_speed: u8,
}

#[derive(Debug, Clone)]
pub struct Tank {
  pub id: u32,
  pub name: String,
  pub pos: Vec2,
  pub angle: f32,
  pub radius: f32,
  pub color: u32,

  // health
  pub health: f32,
  pub max_health: f32,
  pub regen_delay: f32,

  // level/XP
  pub level: u32,
  pub xp: u32,
  pub stat_points: u8,
  pub stats: TankStats,

  // stats
  pub kills: u32,

  // input
  pub input: Vec2,
  pub target_angle: f32,
  pub shooting: bool,

  pub vel: Vec2,

  // cooldowns
  pub shoot_cooldown: f32,
  pub invulnerable_timer: f32,
  pub body_damage_cooldown: f32,
}

impl Tank {
  pub fn new(id: u32, name: String, pos: Vec2) -> Self {
    let mut rng = rand::thread_rng();

    // teams
    let colors: [u32; 4] = [
      0x00B2E1, // blue
      0xF14E54, // red
      0x00E16E, // green
      0xBF7FF5, // purple
    ];
    let color = colors[rng.gen_range(0..colors.len())];

    Self {
      id,
      name,
      pos,
      angle: 0.0,
      radius: crate::BASE_RADIUS,
      color,
      health: BASE_MAX_HEALTH,
      max_health: BASE_MAX_HEALTH,
      regen_delay: 0.0,
      level: 1,
      xp: 0,
      stat_points: 0,
      stats: TankStats::default(),
      kills: 0,
      input: Vec2::default(),
      target_angle: 0.0,
      shooting: false,
      vel: Vec2::default(),
      shoot_cooldown: 0.0,
      invulnerable_timer: 3.0,
      body_damage_cooldown: 0.0,
    }
  }

  pub fn new_arclos(id: u32, name: String, pos: Vec2) -> Self {
    Self {
      id,
      name,
      pos,
      angle: 0.0,
      radius: 64.0,
      color: 0xFFEE8C,
      health: 10000.0,
      max_health: 10000.0,
      regen_delay: 0.0,
      level: 1,
      xp: 0,
      stat_points: 24,
      stats: TankStats {
        body_damage: 255,
        bullet_damage: 255,
        bullet_penetration: 255,
        bullet_speed: 12,
        health_regen: 255,
        max_health: 255,
        movement_speed: 12,
        reload: 24,
      },
      kills: 0,
      input: Vec2::default(),
      target_angle: 0.0,
      shooting: false,
      vel: Vec2::default(),
      shoot_cooldown: 0.0,
      invulnerable_timer: 3.0,
      body_damage_cooldown: 0.0,
    }
  }

  pub fn update(&mut self, dt: f32) {
    // cooldowns
    if self.shoot_cooldown > 0.0 {
      self.shoot_cooldown -= dt;
    }
    if self.invulnerable_timer > 0.0 {
      self.invulnerable_timer -= dt;
    }
    if self.regen_delay > 0.0 {
      self.regen_delay -= dt;
    }
    if self.body_damage_cooldown > 0.0 {
      self.body_damage_cooldown -= dt;
    }

    // calculate stats
    self.max_health = BASE_MAX_HEALTH * (1.0 + self.stats.max_health as f32 * STAT_MULTIPLIER * 2.0);
    let health_regen = BASE_HEALTH_REGEN * (1.0 + self.stats.health_regen as f32 * STAT_MULTIPLIER * 3.0);
    let speed = BASE_SPEED * (1.0 + self.stats.movement_speed as f32 * STAT_MULTIPLIER);

    // health regen
    if self.health < self.max_health && self.regen_delay <= 0.0 {
      self.health = (self.health + health_regen * dt).min(self.max_health);
    }

    // movement
    let acceleration = 600.0 * (1.0 + self.stats.movement_speed as f32 * STAT_MULTIPLIER);
    let friction = 2.0;

    // acceleration
    self.vel.x += self.input.x * acceleration * dt;
    self.vel.y += self.input.y * acceleration * dt;

    // friction
    self.vel.x *= 1.0 / (1.0 + friction * dt);
    self.vel.y *= 1.0 / (1.0 + friction * dt);

    // clamp vel to max speed
    let vel_len = (self.vel.x * self.vel.x + self.vel.y * self.vel.y).sqrt();
    if vel_len > speed {
      self.vel.x = self.vel.x / vel_len * speed;
      self.vel.y = self.vel.y / vel_len * speed;
    }

    // apply vel to position
    self.pos.x += self.vel.x * dt;
    self.pos.y += self.vel.y * dt;

    self.pos.x = self.pos.x.clamp(self.radius, crate::WORLD_SIZE - self.radius);
    self.pos.y = self.pos.y.clamp(self.radius, crate::WORLD_SIZE - self.radius);

    self.angle = self.target_angle;

    // grow on lvl
    self.radius = crate::BASE_RADIUS + (self.level as f32 - 1.0) * 0.5;
  }

  pub fn set_input(&mut self, move_x: f32, move_y: f32, target_angle: f32, shooting: bool) {
    // normalize
    // TODO: normalize() in a Vec2 type
    let len = (move_x * move_x + move_y * move_y).sqrt();
    if len > 0.0 {
      self.input.x = move_x / len;
      self.input.y = move_y / len;
    } else {
      self.input.x = 0.0;
      self.input.y = 0.0;
    }
    self.target_angle = target_angle;
    self.shooting = shooting;
  }

  pub fn try_shoot(&mut self) -> Option<Bullet> {
    if self.shoot_cooldown > 0.0 || !self.shooting {
      return None;
    }

    let reload = BASE_RELOAD / (1.0 + self.stats.reload as f32 * STAT_MULTIPLIER * 1.5);
    self.shoot_cooldown = reload;

    let bullet_speed = BASE_BULLET_SPEED * (1.0 + self.stats.bullet_speed as f32 * STAT_MULTIPLIER);
    let damage = BASE_BULLET_DAMAGE * (1.0 + self.stats.bullet_damage as f32 * STAT_MULTIPLIER * 1.5);
    let penetration = BASE_BULLET_PENETRATION * (1.0 + self.stats.bullet_penetration as f32 * STAT_MULTIPLIER * 2.0);

    // spread
    let mut rng = rand::thread_rng();
    let spread = rng.gen_range(-BASE_BULLET_SPREAD..BASE_BULLET_SPREAD);
    let bullet_angle = self.angle + spread;

    let dir_x = bullet_angle.cos();
    let dir_y = bullet_angle.sin();

    let spawn_x = self.pos.x + dir_x * (self.radius + 15.0);
    let spawn_y = self.pos.y + dir_y * (self.radius + 15.0);

    // recoil
    self.vel.x -= dir_x * BASE_RECOIL;
    self.vel.y -= dir_y * BASE_RECOIL;

    // bullet vel
    let vel_x = dir_x * bullet_speed;
    let vel_y = dir_y * bullet_speed;

    let pos = Vec2::new(spawn_x, spawn_y);
    let vel = Vec2::new(vel_x, vel_y);
    Some(Bullet::new(self.id, pos, vel, damage, penetration, self.color))
  }

  pub fn take_damage(&mut self, damage: f32, from_player: bool) -> bool {
    if self.health <= 0.0 {
      return false;
    }

    if self.invulnerable_timer > 0.0 && from_player {
      return false;
    }

    self.health -= damage;
    self.health = self.health.max(0.0);
    self.regen_delay = 4.0;
    self.health <= 0.0
  }

  pub fn add_xp(&mut self, xp: u32) {
    self.xp += xp;

    // level up
    while self.level < MAX_LEVEL && self.xp >= XP_PER_LEVEL[self.level as usize] {
      self.level += 1;
      self.stat_points += 1;
    }
  }

  pub fn get_body_damage(&self) -> f32 {
    BASE_BODY_DAMAGE * (1.0 + self.stats.body_damage as f32 * STAT_MULTIPLIER * 1.5)
  }

  pub fn can_body_damage(&self) -> bool {
    self.body_damage_cooldown <= 0.0
  }

  pub fn apply_body_damage_cooldown(&mut self) {
    self.body_damage_cooldown = 0.2;
  }

  pub fn upgrade_stat(&mut self, stat_index: u8) -> bool {
    if self.stat_points == 0 {
      return false;
    }

    let stat = match stat_index {
      0 => &mut self.stats.health_regen,
      1 => &mut self.stats.max_health,
      2 => &mut self.stats.body_damage,
      3 => &mut self.stats.bullet_speed,
      4 => &mut self.stats.bullet_penetration,
      5 => &mut self.stats.bullet_damage,
      6 => &mut self.stats.reload,
      7 => &mut self.stats.movement_speed,
      _ => return false,
    };

    if *stat >= 7 {
      return false;
    }

    *stat += 1;
    self.stat_points -= 1;
    true
  }
}
