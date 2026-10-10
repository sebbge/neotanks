use super::wire::Reader;

#[derive(Debug, PartialEq)]
pub enum ClientMessage {
  Ping,
  Join { name: String },
  Input { x: f32, y: f32, left: bool, right: bool, auto: bool, dx: i32, dy: i32 },
  Upgrade { stat: u8 },
  Evolve { mid: u16 },
  Lobby { gid: String },
}
impl ClientMessage {
  const PING: u8 = 0x00;
  const JOIN: u8 = 0x01;
  const INPUT: u8 = 0x02;
  const UPGRADE: u8 = 0x03;
  const EVOLVE: u8 = 0x04;
  const LOBBY: u8 = 0x05;

  pub const MAX_NAME_CHARS: usize = 24; //todo(23)

  pub fn decode(data: &[u8]) -> Option<Self> {
    let mut r = Reader::new(data);
    let msg = match r.u8()? {
      Self::PING => Self::Ping,
      Self::JOIN => Self::Join { name: Self::sanitize_name(r.str8()?) },
      Self::INPUT => {
        let flags = r.u8()?;
        let dx = r.var_i32()?;
        let dy = r.var_i32()?;
        Self::Input {
          x: Self::axis(flags & 0b11),
          y: Self::axis((flags >> 2) & 0b11),
          left: flags & (1 << 4) != 0,
          right: flags & (1 << 5) != 0,
          auto: flags & (1 << 6) != 0,
          dx,
          dy,
        }
      }
      Self::UPGRADE => Self::Upgrade { stat: r.u8()? },
      Self::EVOLVE => Self::Evolve { mid: u16::try_from(r.var_u32()?).ok()? },
      Self::LOBBY => Self::Lobby { gid: r.str8()?.to_string() },
      _ => return None,
    };
    r.is_empty().then_some(msg)
  }

  #[inline]
  fn axis(bits: u8) -> f32 {
    match bits {
      0b00 => -1.0,
      0b10 => 1.0,
      _ => 0.0,
    }
  }

  fn sanitize_name(raw: &str) -> String {
    raw.chars().filter(|c| !c.is_control()).take(Self::MAX_NAME_CHARS).collect::<String>().trim().to_string()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::protocol::wire::WireWrite;
  use bytes::BytesMut;

  #[test]
  fn input_decode() {
    let mut buf = BytesMut::new();
    buf.u8(ClientMessage::INPUT);
    buf.u8((0b10 << 2) | (1 << 4));
    buf.var_i32(-300);
    buf.var_i32(5);
    let input = ClientMessage::Input { x: -1.0, y: 1.0, left: true, right: false, auto: false, dx: -300, dy: 5 };
    assert_eq!(ClientMessage::decode(&buf), Some(input));

    buf.u8(0);
    assert_eq!(ClientMessage::decode(&buf), None);
    assert_eq!(ClientMessage::decode(&[ClientMessage::INPUT, 0]), None);
    assert_eq!(ClientMessage::decode(&[]), None);
    assert_eq!(ClientMessage::decode(&[0xEE]), None);
  }

  #[test]
  fn join_name_sanitized() {
    let mut buf = BytesMut::new();
    buf.u8(ClientMessage::JOIN);
    buf.str8("  a\u{0}b\ncdefghijklmnopqrstuvwxyz0123456789  ");
    let Some(ClientMessage::Join { name }) = ClientMessage::decode(&buf) else { panic!("join not decoded") };
    assert!(!name.chars().any(char::is_control));
    assert_eq!(name, name.trim());
    assert!(name.chars().count() <= ClientMessage::MAX_NAME_CHARS);
  }
}
