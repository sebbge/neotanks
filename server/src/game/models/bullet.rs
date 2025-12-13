use crate::game::Vec2;
const BASE_BULLET_DRAG: f32 = 0.4; // speed reduction per second

#[derive(Debug, Clone)]
pub struct Bullet {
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

impl Bullet {
  pub fn new(owner_id: u32, pos: Vec2, vel: Vec2, damage: f32, penetration: f32, color: u32) -> Self {
    Self {
      id: crate::bullet_id(),
      owner_id,
      pos,
      vel,
      radius: 12.0,
      damage,
      penetration,
      color,
      lifetime: 2.0,
      age: 0.0,
    }
  }

  pub fn update(&mut self, dt: f32) -> bool {
    self.pos.x += self.vel.x * dt;
    self.pos.y += self.vel.y * dt;
    self.lifetime -= dt;
    self.age += dt;

    let drag = 1.0 - BASE_BULLET_DRAG * dt;
    self.vel.x *= drag;
    self.vel.y *= drag;

    self.lifetime > 0.0
      && self.pos.x > 0.0
      && self.pos.x < crate::WORLD_SIZE
      && self.pos.y > 0.0
      && self.pos.y < crate::WORLD_SIZE
  }

  pub fn can_collide(&self) -> bool {
    self.age > 0.05 //50ms
  }

  pub fn hits(&self, target_x: f32, target_y: f32, target_radius: f32) -> bool {
    let dx = self.pos.x - target_x;
    let dy = self.pos.y - target_y;
    let distance = (dx * dx + dy * dy).sqrt();
    distance < self.radius + target_radius
  }

  pub fn apply_damage(&mut self, absorbed: f32) {
    self.penetration -= absorbed;
  }
}
