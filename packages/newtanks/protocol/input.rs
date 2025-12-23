use super::MessageType;
use std::io::{Read, Result};

pub enum ClientMessage {
  Join {
    name: String,
  },
  Leave,
  Input {
    move_x: f32,
    move_y: f32,
    target_angle: f32,
    shooting: bool,
  },
  Ping {
    timestamp: u64,
  },
  Upgrade {
    stat_index: u8,
  },
}
impl ClientMessage {
  pub fn decode(data: &[u8]) -> Result<Self> {
    if data.is_empty() {
      return Err(invalid_data("empty message"));
    }
    let msg_type = MessageType::from_u8(data[0]).ok_or_else(|| invalid_data("unknown message"))?;

    let mut cursor = &data[1..];
    match msg_type {
      MessageType::Join => {
        let name_len = read_u8(&mut cursor)? as usize;
        let name = read_string(&mut cursor, name_len)?;
        Ok(ClientMessage::Join { name })
      }
      MessageType::Leave => Ok(ClientMessage::Leave),
      MessageType::Input => {
        let move_x = read_f32(&mut cursor)?;
        let move_y = read_f32(&mut cursor)?;
        let target_angle = read_f32(&mut cursor)?;
        let shooting = read_u8(&mut cursor)? != 0;
        Ok(ClientMessage::Input {
          move_x,
          move_y,
          target_angle,
          shooting,
        })
      }
      MessageType::Ping => {
        let timestamp = read_u64(&mut cursor)?;
        Ok(ClientMessage::Ping { timestamp })
      }
      MessageType::Upgrade => {
        let stat_index = read_u8(&mut cursor)?;
        Ok(ClientMessage::Upgrade { stat_index })
      }
      _ => Err(invalid_data("invalid message")),
    }
  }
}

fn read_u8(cursor: &mut &[u8]) -> Result<u8> {
  let mut buf = [0u8; 1];
  cursor.read_exact(&mut buf)?;
  Ok(buf[0])
}

fn read_f32(cursor: &mut &[u8]) -> Result<f32> {
  let mut buf = [0u8; 4];
  cursor.read_exact(&mut buf)?;
  Ok(f32::from_le_bytes(buf))
}

fn read_u64(cursor: &mut &[u8]) -> Result<u64> {
  let mut buf = [0u8; 8];
  cursor.read_exact(&mut buf)?;
  Ok(u64::from_le_bytes(buf))
}

fn read_string(cursor: &mut &[u8], len: usize) -> Result<String> {
  let mut buf = vec![0u8; len];
  cursor.read_exact(&mut buf)?;
  String::from_utf8(buf).map_err(|e| invalid_data(&e.to_string()))
}

fn invalid_data(msg: &str) -> std::io::Error {
  std::io::Error::new(std::io::ErrorKind::InvalidData, msg)
}
