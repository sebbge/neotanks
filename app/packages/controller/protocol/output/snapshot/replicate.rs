use super::track::{Aim, Eps};
use super::view::Record;
use crate::protocol::{quant::Quant, wire::WireWrite};
use bytes::BytesMut;
use engine::entity::{Bullet, Entity, Shape, Tank};
use engine::world::{GridEntity, Visible, WorldManager};

pub(super) struct Cx {
  pub(super) tick: u32,
  pub(super) dt: f32,
  pub(super) player_id: u32,
}

pub(super) trait Replicate {
  const KIND: u8;
  const EPS: Eps;

  fn ids(visible: &Visible) -> &[u32];
  fn get(world: &WorldManager, id: u32) -> Option<&Self>;
  fn key(id: u32) -> GridEntity;
  fn entity(&self) -> &Entity;

  fn init(&self, _rec: &mut Record) {}
  fn header(&self, buf: &mut BytesMut);
  fn diff(&self, rec: &mut Record, fields: &mut BytesMut, cx: &Cx, spawn: bool) -> u8;
}

impl Replicate for Tank {
  const KIND: u8 = 0;
  const EPS: Eps = Eps { pos: 2, vel: 1, angle: 64 };

  fn ids(visible: &Visible) -> &[u32] {
    &visible.tanks
  }

  fn get(world: &WorldManager, id: u32) -> Option<&Self> {
    world.tank(id)
  }

  fn key(id: u32) -> GridEntity {
    GridEntity::Tank(id)
  }

  fn entity(&self) -> &Entity {
    self
  }

  fn init(&self, rec: &mut Record) {
    rec.mid = self.mid;
    rec.shots.extend(self.cannons().iter().map(|c| c.shots));
  }

  fn header(&self, buf: &mut BytesMut) {
    buf.var_u32(self.mid as u32);
    buf.u24(self.color);
    buf.str8(&self.name);
  }

  fn diff(&self, rec: &mut Record, fields: &mut BytesMut, cx: &Cx, spawn: bool) -> u8 {
    let is_self = self.id == cx.player_id;
    let aim = if is_self && !spawn { Aim::None } else { Aim::Fixed(Quant::angle(*self.i_angle)) };
    let d = rec.track.diff(cx.tick, Quant::vec(self.pos), Quant::vec(self.motion()), aim, &Self::EPS);
    let mut mask = d.write(fields, false);

    let health = Quant::health(self.health, self.max_health.actual());
    if health != rec.health {
      rec.health = health;
      fields.u8(health);
      mask |= Record::F_HEALTH;
    }

    let cannons = self.cannons();
    let model_changed = self.mid != rec.mid;
    if model_changed || rec.shots.len() != cannons.len() {
      rec.shots.clear();
      rec.shots.extend(cannons.iter().map(|c| c.shots));
    } else {
      let mut fired = 0u32;
      for (i, (c, seen)) in cannons.iter().zip(rec.shots.iter_mut()).enumerate() {
        if c.shots != *seen {
          *seen = c.shots;
          if i < 32 {
            fired |= 1 << i;
          }
        }
      }
      if fired != 0 {
        fields.var_u32(fired);
        mask |= Record::F_FIRE;
      }
    }

    let radius = Quant::radius(self.bbox.radius);
    if self.level != rec.level || radius != rec.radius {
      rec.level = self.level;
      rec.radius = radius;
      fields.u8(self.level);
      fields.var_u32(radius);
      mask |= Record::F_LEVEL;
    }

    if model_changed {
      rec.mid = self.mid;
      fields.var_u32(self.mid as u32);
      mask |= Record::F_MODEL;
    }

    mask
  }
}

impl Replicate for Shape {
  const KIND: u8 = 1;
  const EPS: Eps = Eps { pos: 6, vel: 2, angle: 91 };

  fn ids(visible: &Visible) -> &[u32] {
    &visible.shapes
  }

  fn get(world: &WorldManager, id: u32) -> Option<&Self> {
    world.shape(id)
  }

  fn key(id: u32) -> GridEntity {
    GridEntity::Shape(id)
  }

  fn entity(&self) -> &Entity {
    self
  }

  fn header(&self, buf: &mut BytesMut) {
    buf.u8(self.bbox.sides.unwrap_or_default());
    buf.var_u32(Quant::radius(self.bbox.radius));
    buf.u24(self.color);
  }

  fn diff(&self, rec: &mut Record, fields: &mut BytesMut, cx: &Cx, _spawn: bool) -> u8 {
    let aim = Aim::Spin(Quant::angle(*self.angle), Quant::angular(self.spin_speed * cx.dt));
    let d = rec.track.diff(cx.tick, Quant::vec(self.pos), Quant::vec(self.motion()), aim, &Self::EPS);
    let mut mask = d.write(fields, true);

    let health = Quant::health(self.health, self.max_health.actual());
    if health != rec.health {
      rec.health = health;
      fields.u8(health);
      mask |= Record::F_HEALTH;
    }

    mask
  }
}

impl Replicate for Bullet {
  const KIND: u8 = 2;
  const EPS: Eps = Eps { pos: 8, vel: 4, angle: 0 };

  fn ids(visible: &Visible) -> &[u32] {
    &visible.bullets
  }

  fn get(world: &WorldManager, id: u32) -> Option<&Self> {
    world.bullet(id)
  }

  fn key(id: u32) -> GridEntity {
    GridEntity::Bullet(id)
  }

  fn entity(&self) -> &Entity {
    self
  }

  fn header(&self, buf: &mut BytesMut) {
    buf.u8(self.bbox.sides.unwrap_or_default());
    buf.var_u32(Quant::radius(self.bbox.radius));
    buf.u24(self.color);
  }

  fn diff(&self, rec: &mut Record, fields: &mut BytesMut, cx: &Cx, _spawn: bool) -> u8 {
    let d = rec.track.diff(cx.tick, Quant::vec(self.pos), Quant::vec(self.motion()), Aim::None, &Self::EPS);
    d.write(fields, false)
  }
}
