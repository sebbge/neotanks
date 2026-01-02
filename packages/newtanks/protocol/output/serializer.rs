use engine::entity::{bullet::Bullet, shape::Shape, tank::Tank};
use std::io::{Result, Write};

use super::{Quant, Varint};

pub trait Serialize {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()>;
}

impl Serialize for &Tank {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.pos.split();
    let sides = self.bbox.sides.unwrap_or_default();
    Varint::write_u32(buf, self.id);
    buf.write_all(&self.model.to_le_bytes())?;
    let x = Quant::pos_i32(x);
    let y = Quant::pos_i32(y);
    let angle = Quant::angle_u16(*self.angle);
    Varint::write_i32(buf, x);
    Varint::write_i32(buf, y);
    buf.write_all(&angle.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    buf.write_all(&self.health.to_le_bytes())?;
    buf.write_all(&self.max_health.actual().to_le_bytes())?;
    buf.write_all(&self.bbox.radius.to_le_bytes())?;
    buf.write_all(&sides.to_le_bytes())?;
    //
    buf.write_all(&self.fov.to_le_bytes())?;
    buf.write_all(&[self.cannons().len().min(255) as u8])?;
    for cannon in self.cannons().iter().take(255) {
      buf.write_all(&cannon.recoil.to_le_bytes())?;
    }
    buf.write_all(&self.level.to_le_bytes())?;
    Varint::write_u32(buf, self.xp);
    buf.write_all(&[self.stat_points])?;
    Ok(())
  }
}

impl Serialize for Bullet {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.pos.split();
    let sides = self.bbox.sides.unwrap_or_default();
    Varint::write_u32(buf, self.id);
    let x = Quant::pos_i32(x);
    let y = Quant::pos_i32(y);
    let angle = Quant::angle_u16(*self.angle);
    Varint::write_i32(buf, x);
    Varint::write_i32(buf, y);
    buf.write_all(&angle.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    buf.write_all(&self.bbox.radius.to_le_bytes())?;
    buf.write_all(&sides.to_le_bytes())?;
    //
    Varint::write_u32(buf, self.owner_id);
    Ok(())
  }
}

impl Serialize for Shape {
  fn serialize(&self, buf: &mut Vec<u8>) -> Result<()> {
    let (x, y) = self.pos.split();
    let sides = self.bbox.sides.unwrap_or_default();
    Varint::write_u32(buf, self.id);
    let x = Quant::pos_i32(x);
    let y = Quant::pos_i32(y);
    let angle = Quant::angle_u16(*self.angle);
    Varint::write_i32(buf, x);
    Varint::write_i32(buf, y);
    buf.write_all(&angle.to_le_bytes())?;
    buf.write_all(&self.color.to_le_bytes())?;
    buf.write_all(&self.health.to_le_bytes())?;
    buf.write_all(&self.max_health.actual().to_le_bytes())?;
    buf.write_all(&self.bbox.radius.to_le_bytes())?;
    buf.write_all(&sides.to_le_bytes())?;
    //
    Ok(())
  }
}
