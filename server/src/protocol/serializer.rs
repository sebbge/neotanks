use game::Radius;
use std::io::{Result, Write};

pub struct TankState {
  pub id: u32,
  pub x: f32,
  pub y: f32,
  pub angle: f32,
  pub radius: Radius,
  pub health: f32,
  pub max_health: f32,
  pub level: u32,
  pub xp: u32,
  pub stat_points: u8,
  pub color: u32,
}
impl From<game::Tank> for TankState {
  fn from(t: game::Tank) -> Self {
    let (x, y) = t.data.pos.split();
    Self {
      id: t.data.id,
      x,
      y,
      angle: t.data.angle,
      radius: t.data.radius,
      health: t.data.health,
      max_health: t.data.max_health,
      level: t.data.level,
      xp: t.data.xp,
      stat_points: t.data.stat_points,
      color: t.data.color,
    }
  }
}

impl From<&game::Tank> for TankState {
  fn from(t: &game::Tank) -> Self {
    let (x, y) = t.data.pos.split();
    Self {
      id: t.data.id,
      x,
      y,
      angle: t.data.angle,
      radius: t.data.radius,
      health: t.data.health,
      max_health: t.data.max_health,
      level: t.data.level,
      xp: t.data.xp,
      stat_points: t.data.stat_points,
      color: t.data.color,
    }
  }
}

pub struct BulletState {
  pub id: u32,
  pub owner_id: u32,
  pub x: f32,
  pub y: f32,
  pub radius: Radius,
  pub color: u32,
}
impl From<game::Bullet> for BulletState {
  fn from(b: game::Bullet) -> Self {
    let (x, y) = b.data.pos.split();
    Self {
      id: b.data.id,
      owner_id: b.data.owner_id,
      x,
      y,
      radius: b.data.radius,
      color: b.data.color,
    }
  }
}

impl From<&game::Bullet> for BulletState {
  fn from(b: &game::Bullet) -> Self {
    let (x, y) = b.data.pos.split();
    Self {
      id: b.data.id,
      owner_id: b.data.owner_id,
      x,
      y,
      radius: b.data.radius,
      color: b.data.color,
    }
  }
}

pub struct ShapeState {
  pub id: u32,
  pub shape_type: u8,
  pub x: f32,
  pub y: f32,
  pub angle: f32,
  pub radius: Radius,
  pub health: f32,
  pub max_health: f32,
  pub color: u32,
}
impl From<game::Shape> for ShapeState {
  fn from(s: game::Shape) -> Self {
    let (x, y) = s.pos.split();
    Self {
      id: s.id,
      shape_type: s.shape_type as u8,
      x,
      y,
      angle: s.angle,
      radius: s.radius,
      health: s.health,
      max_health: s.max_health,
      color: s.color,
    }
  }
}

impl From<&game::Shape> for ShapeState {
  fn from(s: &game::Shape) -> Self {
    let (x, y) = s.pos.split();
    Self {
      id: s.id,
      shape_type: s.shape_type as u8,
      x,
      y,
      angle: s.angle,
      radius: s.radius,
      health: s.health,
      max_health: s.max_health,
      color: s.color,
    }
  }
}

pub trait Serialize {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()>;
}

impl Serialize for TankState {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    buf.write_all(&self.id.to_le_bytes())?;
    buf.write_all(&self.x.to_le_bytes())?;
    buf.write_all(&self.y.to_le_bytes())?;
    buf.write_all(&self.angle.to_le_bytes())?;
    buf.write_all(&self.radius.to_le_bytes())?;
    buf.write_all(&self.health.to_le_bytes())?;
    buf.write_all(&self.max_health.to_le_bytes())?;
    buf.write_all(&self.level.to_le_bytes())?;
    buf.write_all(&self.xp.to_le_bytes())?;
    buf.write_all(&[self.stat_points])?;
    buf.write_all(&self.color.to_le_bytes())?;
    Ok(())
  }
}

impl Serialize for BulletState {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    buf.write_all(&self.id.to_le_bytes())?;
    buf.write_all(&self.owner_id.to_le_bytes())?;
    buf.write_all(&self.x.to_le_bytes())?;
    buf.write_all(&self.y.to_le_bytes())?;
    buf.write_all(&self.radius.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    Ok(())
  }
}

impl Serialize for ShapeState {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    buf.write_all(&self.id.to_le_bytes())?;
    buf.write_all(&[self.shape_type])?;
    buf.write_all(&self.x.to_le_bytes())?;
    buf.write_all(&self.y.to_le_bytes())?;
    buf.write_all(&self.angle.to_le_bytes())?;
    buf.write_all(&self.radius.to_le_bytes())?;
    buf.write_all(&self.health.to_le_bytes())?;
    buf.write_all(&self.max_health.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    Ok(())
  }
}
