use super::ballistics::Ballistics;
use engine::meta::tank_module::*;
use std::f32::consts::FRAC_1_SQRT_2 as D;

pub struct Context<'a> {
  pub pos: Vec2,
  pub vel: Vec2,
  pub accel: f32,
  pub radius: f32,
  pub health: f32,
  pub bounds: Rect,
  pub bullets: &'a [SeenBullet],
  pub shapes: &'a [SeenShape],
  pub tanks: &'a [SeenTank],
  pub hostile: &'a [Rect],
  pub dodge: f32,
  pub ram: Option<u32>,
}

#[derive(Default)]
pub struct Steer {
  pub keys: Vec2,
}
impl Steer {
  const OPTIONS: [Vec2; 9] = [
    Vec2::ZERO,
    Vec2::new(1.0, 0.0),
    Vec2::new(D, D),
    Vec2::new(0.0, 1.0),
    Vec2::new(-D, D),
    Vec2::new(-1.0, 0.0),
    Vec2::new(-D, -D),
    Vec2::new(0.0, -1.0),
    Vec2::new(D, -D),
  ];
  const SAMPLES: [f32; 8] = [0.0, 3.0, 6.0, 9.0, 12.0, 16.0, 20.0, 25.0];
  const KEEP_BONUS: f32 = 0.08;
  const BULLET_MARGIN: f32 = 30.0;
  const SHAPE_MARGIN: f32 = 70.0;
  const SHAPE_SCAN: f32 = 700.0;
  const TANK_MARGIN: f32 = 70.0;
  const TANK_SCAN: f32 = 600.0;
  const WALL_MARGIN: f32 = 60.0;
  const BASE_MARGIN: f32 = 150.0;
  const WALL_ZONE: f32 = 1500.0;

  pub fn choose(&mut self, desire: Vec2, ctx: &Context) {
    let idle = (1.0 - desire.length()).max(0.0) * 0.5;
    let mut best = (f32::MIN, self.keys);
    for option in Self::OPTIONS {
      let interest = if option == Vec2::ZERO { idle } else { option.dot(desire) };
      let keep = if option == self.keys { Self::KEEP_BONUS } else { 0.0 };
      let score = interest + keep - Self::danger(option, ctx);
      if score > best.0 {
        best = (score, option);
      }
    }
    self.keys = best.1;
  }

  pub(super) fn wall_pull(pos: Vec2, bounds: &Rect) -> Vec2 {
    let (min, max) = bounds.split();
    let (x0, y0) = (pos - min).split();
    let (x1, y1) = (max - pos).split();
    let near = x0.min(y0).min(x1).min(y1);
    let weight = (1.0 - near / Self::WALL_ZONE).clamp(0.0, 1.0);
    (bounds.center() - pos).normalized() * weight * 1.2
  }

  pub(super) fn segment_gap(r0: Vec2, r1: Vec2) -> f32 {
    let d = r1 - r0;
    let len2 = d.length_squared();
    if len2 <= f32::EPSILON {
      return r0.length();
    }
    let t = (-r0.dot(d) / len2).clamp(0.0, 1.0);
    (r0 + d * t).length()
  }

  fn danger(option: Vec2, ctx: &Context) -> f32 {
    let path = Self::SAMPLES.map(|t| ctx.pos + Ballistics::drive(ctx.vel, ctx.accel, option, t));
    let gap = |pos: Vec2, vel: Vec2| {
      let mut best = f32::MAX;
      for i in 1..Self::SAMPLES.len() {
        let r0 = pos + vel * Self::SAMPLES[i - 1] - path[i - 1];
        let r1 = pos + vel * Self::SAMPLES[i] - path[i];
        best = best.min(Self::segment_gap(r0, r1));
      }
      best
    };
    let hp = ctx.health.max(1.0);
    let mut total = 0.0;

    for b in ctx.bullets {
      let contact = ctx.radius + b.radius;
      let hit = Self::threat(gap(b.pos, b.vel), contact, Self::BULLET_MARGIN);
      if hit > 0.0 {
        total += ctx.dodge * (b.damage / hp).clamp(0.25, 2.0) * hit;
      }
    }

    for s in ctx.shapes {
      let contact = ctx.radius + s.radius;
      if ctx.pos.distance_squared(s.pos) > (contact + Self::SHAPE_SCAN).powi(2) {
        continue;
      }
      let hit = Self::threat(gap(s.pos, s.vel), contact, Self::SHAPE_MARGIN);
      if hit > 0.0 {
        total += 2.5 * (s.damage * 12.0 / hp).clamp(0.4, 3.0) * hit;
      }
    }

    for t in ctx.tanks {
      if Some(t.id) == ctx.ram {
        continue;
      }
      let contact = ctx.radius + t.radius;
      if ctx.pos.distance_squared(t.pos) > (contact + Self::TANK_SCAN).powi(2) {
        continue;
      }
      let hit = Self::threat(gap(t.pos, t.vel), contact, Self::TANK_MARGIN);
      if hit > 0.0 {
        total += 1.2 * hit;
      }
    }

    let end = path[Self::SAMPLES.len() - 1];
    let inside = ctx.bounds.clamp_circle(end, ctx.radius + Self::WALL_MARGIN);
    total += 0.9 * ((end - inside).length() / 200.0).min(1.0);

    if ctx.hostile.iter().any(|base| base.overlaps_circle(end, ctx.radius + Self::BASE_MARGIN)) {
      total += 3.0;
    }

    total
  }

  fn threat(gap: f32, contact: f32, margin: f32) -> f32 {
    if gap <= contact { 1.0 } else { (1.0 - (gap - contact) / margin).max(0.0) }
  }
}
