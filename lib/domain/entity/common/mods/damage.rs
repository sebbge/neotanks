use engine::meta::common_module::*;
// ============================= //

#[derive(Default)]
pub struct BasicDamage;
impl EntityModule for BasicDamage {
  fn on_hit(&mut self, base: &mut Entity, damage: f32) {
    if !base.is_dead() {
      base.take_damage(damage);
    }
  }
}

#[derive(Default)]
pub struct Invincible;
impl EntityModule for Invincible {
  fn on_hit(&mut self, _data: &mut Entity, _damage: f32) {}
}
