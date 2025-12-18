use std::io::{self, Read, Write};

mod serializer;
use serializer::*;

#[repr(u8)]
enum MessageType {
  // client -> server
  Join = 0x01,
  Input = 0x02,
  Ping = 0x03,
  Upgrade = 0x04,

  // server -> client
  Welcome = 0x10,
  WorldState = 0x11,
  PlayerJoined = 0x12,
  PlayerLeft = 0x13,
  Pong = 0x14,
  Death = 0x15,
  Error = 0xFF,
}
impl MessageType {
  fn from_u8(value: u8) -> Option<Self> {
    match value {
      0x01 => Some(Self::Join),
      0x02 => Some(Self::Input),
      0x03 => Some(Self::Ping),
      0x04 => Some(Self::Upgrade),
      0x10 => Some(Self::Welcome),
      0x11 => Some(Self::WorldState),
      0x12 => Some(Self::PlayerJoined),
      0x13 => Some(Self::PlayerLeft),
      0x14 => Some(Self::Pong),
      0x15 => Some(Self::Death),
      0xFF => Some(Self::Error),
      _ => None,
    }
  }
}

pub enum ServerMessage {
  Welcome {
    player_id: u32,
    bounds: game::Rect,
  },
  WorldState {
    tanks: Vec<TankState>,
    bullets: Vec<BulletState>,
    shapes: Vec<ShapeState>,
  },
  PlayerJoined {
    id: u32,
    name: String,
    x: f32,
    y: f32,
  },
  PlayerLeft {
    id: u32,
  },
  Pong {
    timestamp: u64,
  },
  Death {
    killer_id: u32,
    killer_name: String,
    victim_id: u32,
    victim_name: String,
    level: u32,
    score: u32,
    kills: u32,
  },
  #[allow(dead_code)]
  Error {
    message: String,
  },
}
impl ServerMessage {
  pub fn encode(self) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();

    match self {
      ServerMessage::Welcome { player_id, bounds } => {
        buf.write_all(&[MessageType::Welcome as u8])?;
        buf.write_all(&player_id.to_le_bytes())?;

        let ((min_x, min_y), (max_x, max_y)) = bounds.split();
        buf.write_all(&min_x.to_le_bytes())?;
        buf.write_all(&min_y.to_le_bytes())?;
        buf.write_all(&max_x.to_le_bytes())?;
        buf.write_all(&max_y.to_le_bytes())?;
      }

      ServerMessage::WorldState { tanks, bullets, shapes } => {
        buf.write_all(&[MessageType::WorldState as u8])?;

        buf.write_all(&(tanks.len() as u16).to_le_bytes())?;
        for tank in tanks {
          tank.serialize(&mut buf)?;
        }

        buf.write_all(&(bullets.len() as u16).to_le_bytes())?;
        for bullet in bullets {
          bullet.serialize(&mut buf)?;
        }

        buf.write_all(&(shapes.len() as u16).to_le_bytes())?;
        for shape in shapes {
          shape.serialize(&mut buf)?;
        }
      }

      ServerMessage::PlayerJoined { id, name, x, y } => {
        buf.write_all(&[MessageType::PlayerJoined as u8])?;
        buf.write_all(&id.to_le_bytes())?;
        buf.write_all(&x.to_le_bytes())?;
        buf.write_all(&y.to_le_bytes())?;

        let name_bytes = name.as_bytes();
        buf.write_all(&(name_bytes.len() as u8).to_le_bytes())?;
        buf.write_all(name_bytes)?;
      }

      ServerMessage::PlayerLeft { id } => {
        buf.write_all(&[MessageType::PlayerLeft as u8])?;
        buf.write_all(&id.to_le_bytes())?;
      }

      ServerMessage::Pong { timestamp } => {
        buf.write_all(&[MessageType::Pong as u8])?;
        buf.write_all(&timestamp.to_le_bytes())?;
      }

      ServerMessage::Death {
        killer_id,
        killer_name,
        victim_id,
        victim_name,
        level,
        score,
        kills,
      } => {
        buf.write_all(&[MessageType::Death as u8])?;
        buf.write_all(&victim_id.to_le_bytes())?;
        buf.write_all(&killer_id.to_le_bytes())?;
        buf.write_all(&level.to_le_bytes())?;
        buf.write_all(&score.to_le_bytes())?;
        buf.write_all(&kills.to_le_bytes())?;

        let victim_name_bytes = victim_name.as_bytes();
        buf.write_all(&(victim_name_bytes.len() as u8).to_le_bytes())?;
        buf.write_all(victim_name_bytes)?;

        let killer_name_bytes = killer_name.as_bytes();
        buf.write_all(&(killer_name_bytes.len() as u8).to_le_bytes())?;
        buf.write_all(killer_name_bytes)?;
      }

      ServerMessage::Error { message } => {
        buf.write_all(&[MessageType::Error as u8])?;
        let msg_bytes = message.as_bytes();
        buf.write_all(&(msg_bytes.len() as u16).to_le_bytes())?;
        buf.write_all(msg_bytes)?;
      }
    }

    Ok(buf)
  }
}

#[derive(Debug)]
pub enum ClientMessage {
  Join {
    name: String,
  },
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
  pub fn decode(data: &[u8]) -> io::Result<Self> {
    if data.is_empty() {
      return Err(io::Error::new(io::ErrorKind::InvalidData, "Empty message"));
    }

    let msg_type = MessageType::from_u8(data[0])
      .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Unknown message type"))?;

    let mut cursor = &data[1..];

    match msg_type {
      MessageType::Join => {
        let name_len = read_u8(&mut cursor)? as usize;
        let name = read_string(&mut cursor, name_len)?;
        Ok(ClientMessage::Join { name })
      }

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

      _ => Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid client message type")),
    }
  }
}

fn read_u8(cursor: &mut &[u8]) -> io::Result<u8> {
  let mut buf = [0u8; 1];
  cursor.read_exact(&mut buf)?;
  Ok(buf[0])
}

fn read_u64(cursor: &mut &[u8]) -> io::Result<u64> {
  let mut buf = [0u8; 8];
  cursor.read_exact(&mut buf)?;
  Ok(u64::from_le_bytes(buf))
}

fn read_f32(cursor: &mut &[u8]) -> io::Result<f32> {
  let mut buf = [0u8; 4];
  cursor.read_exact(&mut buf)?;
  Ok(f32::from_le_bytes(buf))
}

fn read_string(cursor: &mut &[u8], len: usize) -> io::Result<String> {
  let mut buf = vec![0u8; len];
  cursor.read_exact(&mut buf)?;
  String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
