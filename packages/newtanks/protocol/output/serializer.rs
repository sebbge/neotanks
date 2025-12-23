use engine::entity::{bullet::Bullet, shape::Shape, tank::Tank};
use std::io::{Result, Write};

pub trait Serialize {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()>;
}

impl Serialize for &Tank {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.pos.split();
    let sides = self.bbox.sides.unwrap_or_default();
    buf.write_all(&self.id.to_le_bytes())?;
    buf.write_all(&x.to_le_bytes())?;
    buf.write_all(&y.to_le_bytes())?;
    buf.write_all(&self.angle.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    buf.write_all(&self.health.to_le_bytes())?;
    buf.write_all(&self.max_health.to_le_bytes())?;
    buf.write_all(&self.bbox.radius.to_le_bytes())?;
    buf.write_all(&sides.to_le_bytes())?;
    //
    buf.write_all(&self.fov.to_le_bytes())?;
    buf.write_all(&self.level.to_le_bytes())?;
    buf.write_all(&self.xp.to_le_bytes())?;
    buf.write_all(&[self.stat_points])?;
    Ok(())
  }
}

impl Serialize for Bullet {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.pos.split();
    let sides = self.bbox.sides.unwrap_or_default();
    buf.write_all(&self.id.to_le_bytes())?;
    buf.write_all(&x.to_le_bytes())?;
    buf.write_all(&y.to_le_bytes())?;
    buf.write_all(&self.angle.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    buf.write_all(&self.bbox.radius.to_le_bytes())?;
    buf.write_all(&sides.to_le_bytes())?;
    //
    buf.write_all(&self.owner_id.to_le_bytes())?;
    Ok(())
  }
}

impl Serialize for Shape {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.pos.split();
    let sides = self.bbox.sides.unwrap_or_default();
    buf.write_all(&self.id.to_le_bytes())?;
    buf.write_all(&x.to_le_bytes())?;
    buf.write_all(&y.to_le_bytes())?;
    buf.write_all(&self.angle.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    buf.write_all(&self.health.to_le_bytes())?;
    buf.write_all(&self.max_health.to_le_bytes())?;
    buf.write_all(&self.bbox.radius.to_le_bytes())?;
    buf.write_all(&sides.to_le_bytes())?;
    //
    Ok(())
  }
}
