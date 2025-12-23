use super::EntityBase;

pub struct TankData {
  pub base: EntityBase,
  pub name: String,

  pub base_radius: Radius,
  pub base_fov: f32,
  pub fov: f32,

  pub xp: Xp,
  pub level: u8,
  pub stat_points: u8,
  pub stats: TankStats,
  pub kills: u32,

  // input
  pub input: Vec2,
  pub target_angle: f32,
  pub shooting: bool,

  // timers
  pub regen_delay: f32,
  pub shoot_cooldown: f32,
  pub invulnerable_timer: f32,
  pub body_damage_cooldown: f32,
}
impl TankData {
  pub fn new(base: EntityBase, name: String, fov: f32, xp: Xp) -> Self {
    let radius = base.bbox.radius;

    let level_idx = XP_PER_LEVEL.binary_search(&xp).map(|idx| idx + 1).unwrap_or_else(|idx| idx);
    let level = (level_idx as u8).clamp(1, MAX_LEVEL);
    let stat_points = level.saturating_sub(1);
    Self {
      base,
      name,
      base_radius: radius,
      base_fov: fov,
      fov,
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

  pub fn add_xp(&mut self, xp: Xp) {
    self.xp += xp;

    // level up
    while self.level < MAX_LEVEL && self.xp >= XP_PER_LEVEL[self.level as usize] {
      self.level += 1;
      self.stat_points += 1;
    }
  }
}
