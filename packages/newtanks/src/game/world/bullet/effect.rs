use super::BulletData;

pub trait BulletEffect: Send + Sync {
  fn on_hit(&self, bullet: &mut BulletData, absorbed: f32);
}

pub struct Decay;
impl BulletEffect for Decay {
  fn on_hit(&self, bullet: &mut BulletData, absorbed: f32) {
    bullet.penetration -= absorbed;
  }
}
