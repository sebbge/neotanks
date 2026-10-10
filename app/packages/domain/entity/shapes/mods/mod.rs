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
  fn on_update(&mut self, shape: &mut ShapeData, σ: &Step) -> ModuleAction {
    use engine::types::{Angle, Vec2};
    use rand::Rng;

    shape.vel_apply(σ);

    let spin = Angle::radians(shape.spin_speed * σ.dt);
    shape.angle += spin;

    self.t_drift -= σ.dt;
    if self.t_drift <= 0.0 {
      let mut rng = rand::rng();
      shape.drift_angle = Angle::random(&mut rng);
      self.t_drift = rng.random_range(12.0..24.0);
    }

    const DRIFT_SPEED: f32 = 25.0;

    let delta = Vec2::from_angle_scaled(shape.drift_angle, σ.damp(DRIFT_SPEED));
    shape.base.vel.offset(delta);

    ModuleAction::Keep
  }
}
