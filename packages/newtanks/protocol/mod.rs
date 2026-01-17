mod input;
pub use input::ClientMessage;

mod output;
pub use output::ServerMessage;

mod tools;

//TODO: input / output
#[repr(u8)]
enum MessageType {
  // input
  Ping = 0x00,
  Join = 0x01,
  Leave = 0x02,
  Input = 0x03,
  Upgrade = 0x04,
  Evolve = 0x05,

  // output
  Pong = 0x07,
  PlayerJoined = 0x08,
  PlayerLeft = 0x09,
  Delta = 0xB,
  Death = 0xC,
  Error = 0xD,
  Welcome = 0xE,
}
impl MessageType {
  fn from_u8(value: u8) -> Option<Self> {
    match value {
      0x00 => Some(Self::Ping),
      0x01 => Some(Self::Join),
      0x02 => Some(Self::Leave),
      0x03 => Some(Self::Input),
      0x04 => Some(Self::Upgrade),
      0x05 => Some(Self::Evolve),
      //
      0x07 => Some(Self::Pong),
      0x08 => Some(Self::PlayerJoined),
      0x09 => Some(Self::PlayerLeft),
      0xB => Some(Self::Delta),
      0xC => Some(Self::Death),
      0xD => Some(Self::Error),
      0xE => Some(Self::Welcome),
      _ => None,
    }
  }
}

pub fn err_msg(msg: &str) -> ServerMessage<'_> {
  ServerMessage::Error {
    message: msg.to_string(),
  }
}
