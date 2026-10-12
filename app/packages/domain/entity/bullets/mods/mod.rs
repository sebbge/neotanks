use engine::meta::bullet_module::*;
// ============================= //

#[derive(Default)]
pub struct Projectile;
impl Projectile {
  pub const FRICTION: f32 = 0.9;
  pub const PROPULSION: f32 = 0.1;
}
impl BulletModule for Projectile {
  fn on_update(&mut self, bullet: &mut BulletData, ctx: &mut BulletCtx) -> ModuleAction {
    let σ = ctx.σ;
    bullet.vel_apply(σ);
    bullet.vel.scale(σ.decay(Self::FRICTION));

    let dir = bullet.base.vel.normalized();
    bullet.base.vel.offset(dir * σ.per_s(bullet.speed.actual() * Self::PROPULSION));

    ModuleAction::Keep
  }
}

pub struct Trap(pub f32);
impl Trap {
  pub const FRICTION: f32 = 0.9;
}
impl BulletModule for Trap {
  fn on_update(&mut self, bullet: &mut BulletData, ctx: &mut BulletCtx) -> ModuleAction {
    let σ = ctx.σ;
    bullet.vel_apply(σ);
    bullet.vel.scale(σ.decay(self.0));

    ModuleAction::Keep
  }
}

pub struct Mend {
  heal: f32,
  clear: bool,
}
impl Mend {
  pub const PICKUP: Tags = Tags(1 << 0);
  const ENEMY_SHARE: f32 = 0.4;

  pub const fn new(heal: f32) -> Self {
    Self { heal, clear: false }
  }
}
impl BulletModule for Mend {
  fn on_create(&mut self, bullet: &mut BulletData) {
    bullet.tags = bullet.tags.with(Self::PICKUP);
  }

  fn on_update(&mut self, bullet: &mut BulletData, ctx: &mut BulletCtx) -> ModuleAction {
    self.clear = self.clear
      || ctx.owner.is_none_or(|owner| {
        let reach = owner.radius + bullet.bbox.radius;
        owner.pos.distance_squared(bullet.pos) > reach * reach
      });
    ModuleAction::Keep
  }

  fn touch(&mut self, bullet: &mut BulletData, by: Toucher, fx: &mut Effects) -> Contact {
    let Some(tank) = by.tank else { return Contact::Pass };
    if tank != bullet.owner_id || self.clear {
      bullet.health = 0.0;
      let friendly = tank == bullet.owner_id || bullet.team.allied(by.team);
      fx.heal(tank, if friendly { self.heal } else { self.heal * Self::ENEMY_SHARE });
    }
    Contact::Pass
  }
}

pub struct Drone {
  control: bool,
  range: f32,
  shapes: bool,
  resting: bool,
}
impl Drone {
  const LAUNCH_SPEED: f32 = 1.0 / 3.0;
  const REST: f32 = 400.0;
  const REST_RADII: f32 = 3.0;
  const REST_SPIN: f32 = 0.01;
  const REST_SPIN_GROWTH: f32 = 0.012;
  const REST_ACCEL: f32 = 1.0 / 6.0;
  const RETURN_ACCEL: f32 = 1.0 / 3.0;
  const SIDE_OFFSET: f32 = 1.2;
  const ARRIVE_RADII: f32 = 2.0;

  pub const fn controlled(range: f32) -> Self {
    Self { control: true, range, shapes: true, resting: true }
  }

  pub const fn guard(range: f32) -> Self {
    Self { control: false, range, shapes: false, resting: true }
  }

  fn prey(&self, owner: &Owner, world: &Perception) -> Option<Vec2> {
    let sight = Rect::squarec(owner.pos, self.range * 2.0);
    let near = |pos: &Vec2| owner.pos.distance_squared(*pos);
    let tanks = world
      .tanks_in(sight)
      .filter(|t| t.id != owner.id && !t.invulnerable && !t.team.allied(owner.team))
      .map(|t| t.pos);
    let shapes = world.shapes_in(sight).filter(|_| self.shapes).map(|s| s.pos);
    tanks.chain(shapes).filter(|pos| near(pos) <= self.range * self.range).min_by(|a, b| near(a).total_cmp(&near(b)))
  }
}
impl BulletModule for Drone {
  fn on_create(&mut self, bullet: &mut BulletData) {
    bullet.base.vel.scale(Self::LAUNCH_SPEED);
  }

  fn on_update(&mut self, bullet: &mut BulletData, ctx: &mut BulletCtx) -> ModuleAction {
    let σ = ctx.σ;
    bullet.age = 0.0;
    let Some(owner) = ctx.owner else {
      bullet.health = 0.0;
      return ModuleAction::Keep;
    };

    let mut accel = 1.0;
    let heading = if self.control && !owner.auto {
      let toward = (owner.mouse.pos - bullet.pos).normalized();
      if owner.mouse.right { -toward } else { toward }
    } else if let Some(prey) = self.prey(&owner, ctx.world) {
      (prey - bullet.pos).normalized()
    } else {
      let rest = Self::REST.max(owner.radius * Self::REST_RADII);
      let delta = bullet.pos - owner.pos;
      let unit = delta.length_squared() / (rest * rest);
      if unit <= 1.0 && self.resting {
        accel = Self::REST_ACCEL;
        Vec2::from_angle(Angle::radians(bullet.dir.angle() + σ.per_s(Self::REST_SPIN + Self::REST_SPIN_GROWTH * unit)))
      } else {
        let side = Vec2::from_angle(Angle::radians(delta.angle() + std::f32::consts::FRAC_PI_2));
        let goal = owner.pos + side * owner.radius * Self::SIDE_OFFSET;
        if unit < 0.5 {
          accel = Self::RETURN_ACCEL;
        }
        let arrive = Self::ARRIVE_RADII * owner.radius;
        self.resting = goal.distance_squared(bullet.pos) <= arrive * arrive;
        (goal - bullet.pos).normalized()
      }
    };
    if accel == 1.0 {
      self.resting = false;
    }

    bullet.dir = heading;
    bullet.angle = Angle::radians(heading.angle());
    bullet.vel_apply(σ);
    bullet.vel.scale(σ.decay(Projectile::FRICTION));
    bullet.base.vel.offset(heading * σ.per_s(bullet.speed.actual() * Projectile::PROPULSION * accel));
    bullet.base.pos = σ.bounds.clamp_circle(bullet.pos, bullet.bbox.radius);

    ModuleAction::Keep
  }
}
