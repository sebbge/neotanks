use engine::meta::shape_module::*;
// ============================ //

pub struct Drift {
  pub t_drift: f32,
}
impl Default for Drift {
  fn default() -> Self {
    use rand::Rng;
    Self { t_drift: rand::rng().random_range(3.0..8.0) }
  }
}
impl ShapeModule for Drift {
  fn on_update(&mut self, shape: &mut ShapeData, dt: f32, _bounds: &Rect) -> ModuleAction {
    use engine::types::{Angle, Vec2};
    use rand::Rng;

    shape.vel_apply(dt);

    let spin = Angle::radians(shape.spin_speed * dt);
    shape.angle += spin;

    self.t_drift -= dt;
    if self.t_drift <= 0.0 {
      let mut rng = rand::rng();
      shape.drift_angle = Angle::random(&mut rng);
      self.t_drift = rng.random_range(12.0..24.0);
    }

    const REF_TPS: f32 = 25.0;
    let drift_speed = 25.0 / REF_TPS;

    let delta = Vec2::from_angle_scaled(shape.drift_angle, drift_speed * dt);
    shape.base.vel.offset(delta);

    ModuleAction::Keep
  }
}
