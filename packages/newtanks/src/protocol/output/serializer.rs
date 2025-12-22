use crate::world::{Bullet, Shape, Tank};
use std::io::{Result, Write};

pub trait Serialize {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()>;
}

impl Serialize for &Tank {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.data.pos.split();
    buf.write_all(&self.data.id.to_le_bytes())?;
    buf.write_all(&x.to_le_bytes())?;
    buf.write_all(&y.to_le_bytes())?;
    buf.write_all(&self.data.angle.to_le_bytes())?;
    buf.write_all(&self.data.radius.to_le_bytes())?;
    buf.write_all(&self.data.fov.to_le_bytes())?;
    buf.write_all(&self.data.health.to_le_bytes())?;
    buf.write_all(&self.data.max_health.to_le_bytes())?;
    buf.write_all(&self.data.level.to_le_bytes())?;
    buf.write_all(&self.data.xp.to_le_bytes())?;
    buf.write_all(&[self.data.stat_points])?;
    buf.write_all(&self.data.color.to_le_bytes())?;
    Ok(())
  }
}

impl Serialize for Bullet {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.data.pos.split();
    buf.write_all(&self.data.id.to_le_bytes())?;
    buf.write_all(&self.data.owner_id.to_le_bytes())?;
    buf.write_all(&x.to_le_bytes())?;
    buf.write_all(&y.to_le_bytes())?;
    buf.write_all(&self.data.radius.to_le_bytes())?;
    buf.write_all(&self.data.color.to_le_bytes())?;
    Ok(())
  }
}

impl Serialize for Shape {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.pos.split();
    buf.write_all(&self.id.to_le_bytes())?;
    buf.write_all(&[self.shape_type as u8])?;
    buf.write_all(&x.to_le_bytes())?;
    buf.write_all(&y.to_le_bytes())?;
    buf.write_all(&self.angle.to_le_bytes())?;
    buf.write_all(&self.radius.to_le_bytes())?;
    buf.write_all(&self.health.to_le_bytes())?;
    buf.write_all(&self.max_health.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    Ok(())
  }
}
