use super::{BulletData, BulletEffect};

pub struct Decay;
impl BulletEffect for Decay {
  fn on_hit(&self, bullet: &mut BulletData, absorbed: f32) {
    bullet.penetration -= absorbed;
  }
}
