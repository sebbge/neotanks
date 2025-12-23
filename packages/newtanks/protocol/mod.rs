mod input;
pub use input::ClientMessage;

mod output;
pub use output::ServerMessage;

#[repr(u8)]
enum MessageType {
  // input
  Ping = 0x01,
  Join = 0x02,
  Input = 0x03,
  Upgrade = 0x04,
  Leave = 0x05,

  // output
  Pong = 0x10,
  Welcome = 0x11,
  World = 0x12,
  PlayerJoined = 0x13,
  PlayerLeft = 0x14,
  Death = 0x15,
  Error = 0xFF,
}
impl MessageType {
  fn from_u8(value: u8) -> Option<Self> {
    match value {
      0x01 => Some(Self::Ping),
      0x02 => Some(Self::Join),
      0x03 => Some(Self::Input),
      0x04 => Some(Self::Upgrade),
      0x05 => Some(Self::Leave),
      //
      0x10 => Some(Self::Pong),
      0x11 => Some(Self::Welcome),
      0x12 => Some(Self::World),
      0x13 => Some(Self::PlayerJoined),
      0x14 => Some(Self::PlayerLeft),
      0x15 => Some(Self::Death),
      0xFF => Some(Self::Error),
      _ => None,
    }
  }
}

pub fn err_msg(msg: &str) -> ServerMessage<'_> {
  ServerMessage::Error {
    message: msg.to_string(),
  }
}
