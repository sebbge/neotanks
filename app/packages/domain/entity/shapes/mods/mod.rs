use engine::meta::shape_module::*;
// ============================ //

pub struct Drift {
  pub speed: f32,
}
impl Drift {
  const ORBIT_RATE: f32 = 0.005;
  const WALL_ZONE: f32 = 500.0;
  const WALL_TURN: f32 = 0.05;
  const PUSH: f32 = 0.1;

  fn orbit(shape: &mut ShapeData, σ: &Step, speed: f32) {
    let mut heading = *shape.drift_angle + σ.per_s(Self::ORBIT_RATE * speed * shape.spin_speed.signum());
    if !σ.bounds.shrink(Self::WALL_ZONE).contains(shape.pos) {
      let home = (σ.bounds.center() - shape.pos).angle();
      heading += σ.per_s(Angle::wrap(home - heading).clamp(-Self::WALL_TURN, Self::WALL_TURN));
    }
    shape.drift_angle = Angle::radians(Angle::wrap(heading));
    shape.base.vel.offset(Vec2::from_angle(shape.drift_angle) * σ.per_s(speed * Self::PUSH));
  }
}
impl ShapeModule for Drift {
  fn on_update(&mut self, shape: &mut ShapeData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    shape.vel_apply(σ);
    shape.angle += Angle::radians(shape.spin_speed * σ.dt);
    Self::orbit(shape, σ, self.speed);
    ModuleAction::Keep
  }
}

pub struct Chase {
  pub speed: f32,
  pub accel: f32,
  pub range: f32,
}
impl ShapeModule for Chase {
  fn on_update(&mut self, shape: &mut ShapeData, ctx: &mut Ctx) -> ModuleAction {
    let σ = ctx.σ;
    let world = ctx.world;
    shape.vel_apply(σ);

    let sight = Rect::squarec(shape.pos, self.range * 2.0);
    let target = world
      .tanks_in(sight)
      .filter(|t| !t.invulnerable)
      .map(|t| t.pos)
      .min_by(|a, b| shape.pos.distance_squared(*a).total_cmp(&shape.pos.distance_squared(*b)))
      .filter(|pos| pos.distance(shape.pos) <= self.range);

    match target {
      Some(pos) => {
        let dir = (pos - shape.pos).normalized();
        shape.angle = Angle::radians(dir.angle());
        shape.base.vel.offset(dir * σ.per_s(self.accel));
      }
      None => {
        shape.angle += Angle::radians(shape.spin_speed * σ.dt);
        Drift::orbit(shape, σ, self.speed);
      }
    }
    ModuleAction::Keep
  }
}
