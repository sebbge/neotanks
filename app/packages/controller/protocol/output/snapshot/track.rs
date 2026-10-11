use super::view::Record;
use crate::protocol::wire::WireWrite;
use bytes::BytesMut;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Track {
  pub p: [i32; 2],
  pub v: [i32; 2],
  pub a: u16,
  pub w: i32,
  pub base: u32,
}
impl Track {
  pub fn at(base: u32) -> Self {
    Self { base, ..Self::default() }
  }

  #[inline]
  fn dt(&self, t: u32) -> i32 {
    t.wrapping_sub(self.base) as i32
  }

  #[inline]
  pub fn pos_at(&self, t: u32) -> [i32; 2] {
    let dt = self.dt(t);
    [self.p[0].wrapping_add(self.v[0].wrapping_mul(dt)), self.p[1].wrapping_add(self.v[1].wrapping_mul(dt))]
  }

  #[inline]
  pub fn angle_at(&self, t: u32) -> u16 {
    (self.a as i32).wrapping_add(self.w.wrapping_mul(self.dt(t))) as u16
  }

  #[inline]
  pub fn rebase(&mut self, t: u32) {
    self.p = self.pos_at(t);
    self.a = self.angle_at(t);
    self.base = t;
  }
}

pub struct Eps {
  pub pos: i32,
  pub vel: i32,
  pub angle: i32,
}

pub enum Aim {
  None,
  Fixed(u16),
  Spin(u16, i32),
}

pub struct TrackDelta {
  pub dp: Option<[i32; 2]>,
  pub dv: Option<[i32; 2]>,
  pub da: Option<(i32, i32)>,
}
impl TrackDelta {
  pub(super) fn write(&self, fields: &mut BytesMut, spin: bool) -> u16 {
    let mut mask = 0u16;
    if let Some(dp) = self.dp {
      fields.var_i32(dp[0]);
      fields.var_i32(dp[1]);
      mask |= Record::F_POS;
    }
    if let Some(dv) = self.dv {
      fields.var_i32(dv[0]);
      fields.var_i32(dv[1]);
      mask |= Record::F_VEL;
    }
    if let Some((da, dw)) = self.da {
      fields.var_i32(da);
      if spin {
        fields.var_i32(dw);
      }
      mask |= Record::F_ANGLE;
    }
    mask
  }
}

#[inline]
fn max_abs(v: [i32; 2]) -> i32 {
  v[0].wrapping_abs().max(v[1].wrapping_abs())
}

impl Track {
  pub fn diff(&mut self, t: u32, pos: [i32; 2], vel: [i32; 2], aim: Aim, eps: &Eps) -> TrackDelta {
    let pred = self.pos_at(t);
    let dp = [pos[0].wrapping_sub(pred[0]), pos[1].wrapping_sub(pred[1])];
    let dv = [vel[0].wrapping_sub(self.v[0]), vel[1].wrapping_sub(self.v[1])];

    let send_pos = max_abs(dp) > eps.pos;
    let send_vel = max_abs(dv) > eps.vel;
    let da = match aim {
      Aim::None => None,
      Aim::Fixed(a) => {
        let da = a.wrapping_sub(self.angle_at(t)) as i16 as i32;
        (da.abs() > eps.angle).then_some((da, 0))
      }
      Aim::Spin(a, w) => {
        let da = a.wrapping_sub(self.angle_at(t)) as i16 as i32;
        let dw = w.wrapping_sub(self.w);
        (da.abs() > eps.angle || dw != 0).then_some((da, dw))
      }
    };

    if send_pos || send_vel || da.is_some() {
      self.rebase(t);
    }
    if send_pos {
      self.p = [self.p[0].wrapping_add(dp[0]), self.p[1].wrapping_add(dp[1])];
    }
    if send_vel {
      self.v = vel;
    }
    if let Some((da, dw)) = da {
      self.a = (self.a as i32).wrapping_add(da) as u16;
      self.w = self.w.wrapping_add(dw);
    }

    TrackDelta { dp: send_pos.then_some(dp), dv: send_vel.then_some(dv), da }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::protocol::output::snapshot::replicate::Replicate;
  use engine::entity::{Shape, Tank};

  fn apply(mirror: &mut Track, t: u32, d: &TrackDelta) {
    if d.dp.is_some() || d.dv.is_some() || d.da.is_some() {
      mirror.rebase(t);
    }
    if let Some(dp) = d.dp {
      mirror.p = [mirror.p[0] + dp[0], mirror.p[1] + dp[1]];
    }
    if let Some(dv) = d.dv {
      mirror.v = [mirror.v[0] + dv[0], mirror.v[1] + dv[1]];
    }
    if let Some((da, dw)) = d.da {
      mirror.a = (mirror.a as i32 + da) as u16;
      mirror.w += dw;
    }
  }

  #[test]
  fn mirror_follows_noisy_motion() {
    let mut seed = 0x1234_5678u32;
    let mut rand = move || {
      seed ^= seed << 13;
      seed ^= seed >> 17;
      seed ^= seed << 5;
      (seed % 21) as i32 - 10
    };

    let (mut server, mut client) = (Track::at(0), Track::at(0));
    let (mut pos, mut vel, mut angle, mut w) = ([1000i32, -2000i32], [0i32, 0i32], 65000u16, 300i32);
    for t in 1..2000u32 {
      vel = [vel[0] + rand(), vel[1] + rand()];
      pos = [pos[0] + vel[0], pos[1] + vel[1]];
      w += rand() / 5;
      angle = (angle as i32 + w) as u16;

      let d = server.diff(t, pos, vel, Aim::Spin(angle, w), &Shape::EPS);
      apply(&mut client, t, &d);
      assert_eq!(server, client);

      let p = server.pos_at(t);
      assert!((p[0] - pos[0]).abs() <= Shape::EPS.pos && (p[1] - pos[1]).abs() <= Shape::EPS.pos);
      let da = angle.wrapping_sub(server.angle_at(t)) as i16 as i32;
      assert!(da.abs() <= Shape::EPS.angle);
    }
  }

  #[test]
  fn constant_motion_needs_no_updates() {
    let mut track = Track::at(0);
    let vel = [24, -7];
    let first = track.diff(1, [24, -7], vel, Aim::None, &Tank::EPS);
    assert!(first.dp.is_some() && first.dv.is_some());
    for t in 2..200u32 {
      let pos = [24 * t as i32, -7 * t as i32];
      let d = track.diff(t, pos, vel, Aim::None, &Tank::EPS);
      assert!(d.dp.is_none() && d.dv.is_none() && d.da.is_none(), "tick {t}");
    }
  }
}
