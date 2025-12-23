use engine::{
  entity::{bullet::Bullet, shape::Shape, tank::Tank},
  types::{Id, Rect},
};

use super::MessageType;
use std::io::Write;

mod serializer;
use serializer::Serialize;

pub enum ServerMessage<'a> {
  Welcome {
    player_id: Id,
    bounds: Rect,
  },
  World {
    tanks: Vec<&'a Tank>,
    bullets: Vec<&'a Bullet>,
    shapes: Vec<&'a Shape>,
  },
  PlayerJoined {
    id: Id,
    name: String,
    x: f32,
    y: f32,
  },
  PlayerLeft {
    id: Id,
  },
  Pong {
    timestamp: u64,
  },
  Death {
    killer_id: Id,
    killer_name: String,
    victim_id: Id,
    victim_name: String,
    level: u8,
    score: u32,
    kills: u32,
  },
  Error {
    message: String,
  },
}
impl ServerMessage<'_> {
  pub fn encode(self) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();

    match self {
      ServerMessage::Welcome { player_id, bounds } => {
        buf.write_all(&[MessageType::Welcome as u8])?;
        buf.write_all(&player_id.to_le_bytes())?;

        let (min, max) = bounds.split();
        let (min_x, min_y) = min.split();
        let (max_x, max_y) = max.split();
        buf.write_all(&min_x.to_le_bytes())?;
        buf.write_all(&min_y.to_le_bytes())?;
        buf.write_all(&max_x.to_le_bytes())?;
        buf.write_all(&max_y.to_le_bytes())?;
      }

      ServerMessage::World { tanks, bullets, shapes } => {
        buf.write_all(&[MessageType::World as u8])?;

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
