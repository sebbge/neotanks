use engine::types::ModelId;

use super::{MessageType, tools::Quant};
use std::io::{Read, Result};

pub enum ClientMessage {
  Ping,
  Join {
    name: String,
  },
  Leave,
  Input {
    x: f32,
    y: f32,
    ma: f32,
    ml: bool,
    mr: bool,
    mx: f32,
    my: f32,
  },
  Evolve {
    mid: ModelId,
  },
  Upgrade {
    stat: u8,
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
      MessageType::Input => {
        let flags = read_u8(&mut cursor)?;
        let q_angle = read_u16(&mut cursor)?;

        let x_bits = flags & 0b11;
        let y_bits = (flags >> 2) & 0b11;

        let x = match x_bits {
          0b00 => -1.0,
          0b01 => 0.0,
          0b10 => 1.0,
          _ => 0.0,
        };
        let y = match y_bits {
          0b00 => -1.0,
          0b01 => 0.0,
          0b10 => 1.0,
          _ => 0.0,
        };

        let ma = Quant::deq_angle_u16(q_angle);
        let ml = (flags & (1 << 4)) != 0;
        let mr = (flags & (1 << 5)) != 0;
        let mx = read_f32(&mut cursor)?;
        let my = read_f32(&mut cursor)?;
        Ok(ClientMessage::Input {
          x,
          y,
          ma,
          ml,
          mr,
          mx,
          my,
        })
      }

      MessageType::Join => {
        let name_len = read_u8(&mut cursor)? as usize;
        let name = read_string(&mut cursor, name_len)?;
        Ok(ClientMessage::Join { name })
      }

      MessageType::Leave => Ok(ClientMessage::Leave),
      MessageType::Ping => Ok(ClientMessage::Ping),

      MessageType::Upgrade => {
        let stat = read_u8(&mut cursor)?;
        Ok(ClientMessage::Upgrade { stat })
      }
      MessageType::Evolve => {
        let mid = read_u16(&mut cursor)?;
        println!("mid evo: {}", mid);
        Ok(ClientMessage::Evolve { mid })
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

fn read_u16(cursor: &mut &[u8]) -> Result<u16> {
  let mut buf = [0u8; 2];
  cursor.read_exact(&mut buf)?;
  Ok(u16::from_le_bytes(buf))
}

fn read_f32(cursor: &mut &[u8]) -> Result<f32> {
  let mut buf = [0u8; 4];
  cursor.read_exact(&mut buf)?;
  Ok(f32::from_le_bytes(buf))
}

fn read_string(cursor: &mut &[u8], len: usize) -> Result<String> {
  let mut buf = vec![0u8; len];
  cursor.read_exact(&mut buf)?;
  String::from_utf8(buf).map_err(|e| invalid_data(&e.to_string()))
}

fn invalid_data(msg: &str) -> std::io::Error {
  std::io::Error::new(std::io::ErrorKind::InvalidData, msg)
}
