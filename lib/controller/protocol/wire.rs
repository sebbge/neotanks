use bytes::{BufMut, BytesMut};
use engine::types::Paint;

#[inline]
fn zigzag(v: i32) -> u32 {
  ((v << 1) ^ (v >> 31)) as u32
}

#[inline]
fn unzigzag(v: u32) -> i32 {
  ((v >> 1) as i32) ^ -((v & 1) as i32)
}

struct PaintTag;
impl PaintTag {
  const AUTO: u8 = 0;
  const OWN: u8 = 1;
  const TEAM: u8 = 2;
  const RGB: u8 = 3;
}

pub trait WireWrite {
  fn u8(&mut self, v: u8);
  fn opt_u8(&mut self, v: Option<u8>);
  fn u16(&mut self, v: u16);
  fn u24(&mut self, v: u32);
  fn f32(&mut self, v: f32);
  fn var_u32(&mut self, v: u32);
  fn var_i32(&mut self, v: i32);
  fn str8(&mut self, s: &str);
  fn str_var(&mut self, s: &str);
  fn paint(&mut self, p: Paint, own: bool);
}

impl WireWrite for BytesMut {
  #[inline]
  fn u8(&mut self, v: u8) {
    self.put_u8(v);
  }

  #[inline]
  fn opt_u8(&mut self, v: Option<u8>) {
    self.put_u8(v.unwrap_or(u8::MAX));
  }

  #[inline]
  fn u16(&mut self, v: u16) {
    self.put_u16_le(v);
  }

  #[inline]
  fn u24(&mut self, v: u32) {
    self.put_slice(&v.to_le_bytes()[..3]);
  }

  #[inline]
  fn f32(&mut self, v: f32) {
    self.put_f32_le(v);
  }

  #[inline]
  fn var_u32(&mut self, mut v: u32) {
    while v >= 0x80 {
      self.put_u8((v as u8 & 0x7F) | 0x80);
      v >>= 7;
    }
    self.put_u8(v as u8);
  }

  #[inline]
  fn var_i32(&mut self, v: i32) {
    self.var_u32(zigzag(v));
  }

  fn str8(&mut self, s: &str) {
    let s = truncate(s, u8::MAX as usize);
    self.put_u8(s.len() as u8);
    self.put_slice(s.as_bytes());
  }

  fn str_var(&mut self, s: &str) {
    self.var_u32(s.len() as u32);
    self.put_slice(s.as_bytes());
  }

  fn paint(&mut self, p: Paint, own: bool) {
    match p {
      Paint::Auto if own => self.u8(PaintTag::OWN),
      Paint::Auto => self.u8(PaintTag::AUTO),
      Paint::Team(team) => {
        self.u8(PaintTag::TEAM);
        self.u8(team);
      }
      Paint::Rgb(rgb) => {
        self.u8(PaintTag::RGB);
        self.u24(rgb);
      }
    }
  }
}

fn truncate(s: &str, max: usize) -> &str {
  if s.len() <= max {
    return s;
  }
  let mut end = max;
  while !s.is_char_boundary(end) {
    end -= 1;
  }
  &s[..end]
}

pub struct Reader<'a> {
  buf: &'a [u8],
}
impl<'a> Reader<'a> {
  pub fn new(buf: &'a [u8]) -> Self {
    Self { buf }
  }

  pub fn is_empty(&self) -> bool {
    self.buf.is_empty()
  }

  pub fn u8(&mut self) -> Option<u8> {
    let (&v, rest) = self.buf.split_first()?;
    self.buf = rest;
    Some(v)
  }

  #[cfg(test)]
  pub fn u16(&mut self) -> Option<u16> {
    let bytes = self.take(2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
  }

  #[cfg(test)]
  pub fn paint(&mut self) -> Option<Paint> {
    match self.u8()? {
      PaintTag::AUTO | PaintTag::OWN => Some(Paint::Auto),
      PaintTag::TEAM => self.u8().map(Paint::Team),
      PaintTag::RGB => self.u24().map(Paint::Rgb),
      _ => None,
    }
  }

  #[cfg(test)]
  pub fn f32(&mut self) -> Option<f32> {
    let bytes = self.take(4)?;
    Some(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
  }

  #[cfg(test)]
  pub fn str_var(&mut self) -> Option<&'a str> {
    let len = self.var_u32()? as usize;
    std::str::from_utf8(self.take(len)?).ok()
  }

  #[cfg(test)]
  pub fn u24(&mut self) -> Option<u32> {
    let bytes = self.take(3)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]))
  }

  pub fn var_u32(&mut self) -> Option<u32> {
    let mut out = 0u32;
    for i in 0..5 {
      let byte = self.u8()?;
      out |= ((byte & 0x7F) as u32) << (7 * i);
      if byte & 0x80 == 0 {
        return Some(out);
      }
    }
    None
  }

  pub fn var_i32(&mut self) -> Option<i32> {
    self.var_u32().map(unzigzag)
  }

  pub fn str8(&mut self) -> Option<&'a str> {
    let len = self.u8()? as usize;
    std::str::from_utf8(self.take(len)?).ok()
  }

  fn take(&mut self, n: usize) -> Option<&'a [u8]> {
    if self.buf.len() < n {
      return None;
    }
    let (head, rest) = self.buf.split_at(n);
    self.buf = rest;
    Some(head)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn varint_roundtrip() {
    for (v, len) in [(0u32, 1), (127, 1), (128, 2), (16383, 2), (16384, 3), (u32::MAX, 5)] {
      let mut buf = BytesMut::new();
      buf.var_u32(v);
      assert_eq!(buf.len(), len, "length of {v}");
      let mut r = Reader::new(&buf);
      assert_eq!(r.var_u32(), Some(v));
      assert!(r.is_empty());
    }
    for v in [0, 1, -1, 63, -64, 64, i32::MAX, i32::MIN] {
      let mut buf = BytesMut::new();
      buf.var_i32(v);
      if (-64..64).contains(&v) {
        assert_eq!(buf.len(), 1, "small {v} must fit one byte");
      }
      assert_eq!(Reader::new(&buf).var_i32(), Some(v));
    }
  }

  #[test]
  fn varint_rejects_overlong() {
    assert_eq!(Reader::new(&[0xFF; 6]).var_u32(), None);
    assert_eq!(Reader::new(&[0x80]).var_u32(), None);
  }

  #[test]
  fn str8_char_boundary() {
    let long = "é".repeat(200);
    let mut buf = BytesMut::new();
    buf.str8(&long);
    let mut r = Reader::new(&buf);
    let s = r.str8().unwrap();
    assert!(s.len() <= u8::MAX as usize && long.starts_with(s));
    assert!(r.is_empty());
  }
}
