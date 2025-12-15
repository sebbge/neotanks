use super::BulletData;

pub trait BulletEffect: Send + Sync {
  fn on_hit(&self, bullet: &mut BulletData, absorbed: f32);
}

mod decay;
pub use decay::Decay;
