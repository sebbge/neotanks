use crate::game::Vec2;
use std::sync::Arc;

//
mod movement;
use movement::BulletMovement;

//
mod effect;
use effect::BulletEffect;

// factories

// mod anchor_bullet;
// pub use anchor_bullet::AnchorBullet;
mod basic_bullet;
pub use basic_bullet::BasicBullet;
// mod drone_bullet;
// pub use drone_bullet::DroneBullet;

const STAT_MULTIPLIER: f32 = 0.1;
pub fn stat_scale(base: f32, stat: u8) -> f32 {
  base * (1.0 + stat as f32 * STAT_MULTIPLIER)
}

pub trait BulletFactory: Send + Sync {
  #[allow(clippy::too_many_arguments)]
  fn create(
    &self,
    owner_id: u32,
    pos: Vec2,
    vel: Vec2,
    color: u32,
    speed_stat: u8,
    damage_stat: u8,
    penetration_stat: u8,
  ) -> Bullet;
}

pub struct BulletData {
  pub id: u32,
  pub owner_id: u32,
  pub pos: Vec2,
  pub vel: Vec2,
  pub radius: f32,
  pub damage: f32,
  pub penetration: f32,
  pub color: u32,
  pub lifetime: f32,
  pub age: f32,
}
impl BulletData {
  pub fn can_collide(&self) -> bool {
    self.age > 0.05
  }

  pub fn hits(&self, target: Vec2, target_radius: f32) -> bool {
    let d = self.pos - target;
    d.length_squared() < (self.radius + target_radius).powi(2)
  }
}

pub struct BulletContext {
  pub cursor: Vec2,
  pub world_size: f32,
}

pub struct Bullet {
  pub data: BulletData,
  movement: Arc<dyn BulletMovement>,
  effect: Arc<dyn BulletEffect>,
}
impl Bullet {
  pub fn new(data: BulletData, mov: impl BulletMovement + 'static, effect: impl BulletEffect + 'static) -> Self {
    Self {
      data,
      movement: Arc::new(mov),
      effect: Arc::new(effect),
    }
  }

  pub fn update(&mut self, dt: f32, ctx: &BulletContext) -> bool {
    self.movement.update(&mut self.data, dt, ctx);

    self.data.lifetime > 0.0
      && self.data.pos.x > 0.0
      && self.data.pos.x < ctx.world_size
      && self.data.pos.y > 0.0
      && self.data.pos.y < ctx.world_size
  }

  pub fn apply_damage(&mut self, absorbed: f32) {
    self.effect.on_hit(&mut self.data, absorbed);
  }
}
