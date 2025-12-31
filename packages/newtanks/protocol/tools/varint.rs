#![allow(dead_code)]
use std::io;

pub struct Varint;
impl Varint {
  #[inline]
  pub fn write_u32(buf: &mut Vec<u8>, mut value: u32) {
    while value >= 0x80 {
      buf.push(((value as u8) & 0x7F) | 0x80);
      value >>= 7;
    }
    buf.push(value as u8);
  }

  #[inline]
  pub fn write_i64(buf: &mut Vec<u8>, value: i64) {
    Self::write_u64(buf, Self::zigzag_i64(value));
  }

  #[inline]
  pub fn write_u64(buf: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
      buf.push(((value as u8) & 0x7F) | 0x80);
      value >>= 7;
    }
    buf.push(value as u8);
  }

  #[inline]
  pub fn write_i32(buf: &mut Vec<u8>, value: i32) {
    Self::write_u32(buf, Self::zigzag_i32(value));
  }

  #[inline]
  pub fn read_i64(cursor: &mut &[u8]) -> io::Result<i64> {
    let raw = Self::read_u64(cursor)?;
    Ok(Self::unzigzag_i64(raw))
  }

  #[inline]
  pub fn read_u64(cursor: &mut &[u8]) -> io::Result<u64> {
    let mut out: u64 = 0;
    let mut shift: u32 = 0;

    for _ in 0..10 {
      if cursor.is_empty() {
        return Err(invalid_data("unexpected eof"));
      }
      let byte = cursor[0];
      *cursor = &cursor[1..];

      out |= ((byte & 0x7F) as u64) << shift;
      if (byte & 0x80) == 0 {
        return Ok(out);
      }
      shift += 7;
    }

    Err(invalid_data("varint u64 too long"))
  }

  #[inline]
  pub fn read_u32(cursor: &mut &[u8]) -> io::Result<u32> {
    let mut out: u32 = 0;
    let mut shift: u32 = 0;

    for _ in 0..5 {
      if cursor.is_empty() {
        return Err(invalid_data("unexpected eof"));
      }
      let byte = cursor[0];
      *cursor = &cursor[1..];

      out |= ((byte & 0x7F) as u32) << shift;
      if (byte & 0x80) == 0 {
        return Ok(out);
      }
      shift += 7;
    }

    Err(invalid_data("varint u32 too long"))
  }

  #[inline]
  pub fn read_i32(cursor: &mut &[u8]) -> io::Result<i32> {
    let raw = Self::read_u32(cursor)?;
    Ok(Self::unzigzag_i32(raw))
  }

  #[inline]
  pub fn zigzag_i32(value: i32) -> u32 {
    ((value << 1) ^ (value >> 31)) as u32
  }

  #[inline]
  pub fn unzigzag_i32(value: u32) -> i32 {
    ((value >> 1) as i32) ^ (-((value & 1) as i32))
  }

  #[inline]
  pub fn zigzag_i64(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)) as u64
  }

  #[inline]
  pub fn unzigzag_i64(value: u64) -> i64 {
    ((value >> 1) as i64) ^ (-((value & 1) as i64))
  }
}

#[inline]
fn invalid_data(msg: &str) -> io::Error {
  io::Error::new(io::ErrorKind::InvalidData, msg)
}
