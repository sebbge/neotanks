use super::MessageType;
use super::tools::{Quant, Varint};
use engine::{
  entity::{Bullet, Shape, Tank},
  meta::defs::TankDef,
  types::Rect,
};

use std::io::Write;

mod bitmask;

pub enum ServerMessage<'a> {
  Pong {
    id: u32,
    tps: u16,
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
  Delta {
    tanks_updated: Vec<(u8, &'a Tank)>,
    tanks_removed: Vec<u32>,
    bullets_updated: Vec<(u8, &'a Bullet)>,
    bullets_removed: Vec<u32>,
    shapes_updated: Vec<(u8, &'a Shape)>,
    shapes_removed: Vec<u32>,
  },
  Death {
    killer_id: u32,
    killer_name: String,
    victim_id: u32,
    victim_name: String,
    level: u8,
    score: u32,
    kills: u32,
  },
  Error {
    message: String,
  },
  Welcome {
    id: u32,
    bounds: Rect,
    defs: Vec<TankDef>,
  },
}
impl ServerMessage<'_> {
  pub fn encode(self) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();

    match self {
      ServerMessage::Welcome { id, bounds, defs } => {
        buf.write_all(&[MessageType::Welcome as u8])?;
        Varint::write_u32(&mut buf, id);

        let (min, max) = bounds.split();
        let (min_x, min_y) = min.split();
        let (max_x, max_y) = max.split();
        let min_x = Quant::pos_i32(min_x);
        let min_y = Quant::pos_i32(min_y);
        let max_x = Quant::pos_i32(max_x);
        let max_y = Quant::pos_i32(max_y);
        Varint::write_i32(&mut buf, min_x);
        Varint::write_i32(&mut buf, min_y);
        Varint::write_i32(&mut buf, max_x);
        Varint::write_i32(&mut buf, max_y);

        buf.write_all(&[defs.len().min(255) as u8])?;
        for def in defs.iter().take(255) {
          buf.write_all(&def.mid.to_le_bytes())?;

          let to_count = def.to.len().min(255) as u8;
          buf.write_all(&[to_count])?;
          for evo in def.to.iter().take(255) {
            buf.write_all(&evo.mid.to_le_bytes())?;
            buf.write_all(&(evo.level as u8).to_le_bytes())?;
          }

          buf.write_all(&def.bbox.radius.to_le_bytes())?;
          buf.write_all(&def.bbox.sides.unwrap_or_default().to_le_bytes())?;

          buf.write_all(&[def.cannons.len().min(255) as u8])?;
          for c in def.cannons.iter().take(255) {
            let (dist_x, dist_y) = c.dist.split();
            buf.write_all(&dist_x.to_le_bytes())?;
            buf.write_all(&dist_y.to_le_bytes())?;
            buf.write_all(&c.angle_offset.to_le_bytes())?;
            buf.write_all(&c.bbox.radius.to_le_bytes())?;
            let vert_count: u8 = c.bbox.vertices.len().min(255) as u8;
            buf.write_all(&[vert_count])?;
            for v in c.bbox.vertices.iter().take(255) {
              let (vx, vy) = v.split();
              buf.write_all(&vx.to_le_bytes())?;
              buf.write_all(&vy.to_le_bytes())?;
            }

            buf.write_all(&c.retract.to_le_bytes())?;
            buf.write_all(&c.bullet_bbox.radius.to_le_bytes())?;
            buf.write_all(&c.bullet_bbox.sides.unwrap_or_default().to_le_bytes())?;
          }
        }
      }
      ServerMessage::Delta {
        tanks_updated,
        tanks_removed,
        bullets_updated,
        bullets_removed,
        shapes_updated,
        shapes_removed,
      } => {
        use bitmask::*;

        buf.write_all(&[MessageType::Delta as u8])?;

        Varint::write_u32(&mut buf, tanks_updated.len() as u32);
        for (set, t) in tanks_updated {
          let mask = tank::set_to_mask(set);
          Varint::write_u32(&mut buf, t.id);
          buf.write_all(&[mask])?;
          if mask & tank::TANK_F_POS != 0 {
            let (x, y) = t.pos.split();
            let x = Quant::pos_i32(x);
            let y = Quant::pos_i32(y);
            Varint::write_i32(&mut buf, x);
            Varint::write_i32(&mut buf, y);

            let (vx, vy) = t.vel.split();
            buf.write_all(&vx.to_le_bytes())?;
            buf.write_all(&vy.to_le_bytes())?;
          }
          if mask & tank::TANK_F_ANGLE != 0 {
            let a = Quant::angle_u16(*t.i_angle);
            buf.write_all(&a.to_le_bytes())?;
          }
          if mask & tank::TANK_F_RECOILS != 0 {
            buf.write_all(&[t.cannons().len().min(255) as u8])?;
            for cannon in t.cannons().iter().take(255) {
              buf.write_all(&cannon.recoil.to_le_bytes())?;
            }
          }
          if mask & tank::TANK_F_HEALTH != 0 {
            buf.write_all(&t.health.to_le_bytes())?;
          }
          if mask & tank::TANK_F_PROGRESS != 0 {
            buf.write_all(&t.level.to_le_bytes())?;
            Varint::write_u32(&mut buf, t.xp);
            buf.write_all(&[t.stat_points])?;

            let stats = t.stats();
            buf.write_all(&[stats.len().min(255) as u8])?;
            for (id, value, max) in stats.iter().take(255) {
              buf.write_all(&[*id, *value, *max])?;
            }
          }
          if mask & tank::TANK_F_PROPS != 0 {
            buf.write_all(&t.max_health.actual().to_le_bytes())?;
            buf.write_all(&t.fov.actual().to_le_bytes())?;
          }
          if mask & tank::TANK_F_STATIC != 0 {
            buf.write_all(&t.mid.to_le_bytes())?;
            buf.write_all(&t.color.to_le_bytes())?;
            buf.write_all(&t.bbox.radius.to_le_bytes())?;
            buf.write_all(&t.bbox.sides.unwrap_or_default().to_le_bytes())?;
          }
        }

        Varint::write_u32(&mut buf, tanks_removed.len() as u32);
        for id in tanks_removed {
          Varint::write_u32(&mut buf, id);
        }

        Varint::write_u32(&mut buf, bullets_updated.len() as u32);
        for (set, b) in bullets_updated {
          let mask = bullet::set_to_mask(set);
          Varint::write_u32(&mut buf, b.id);
          buf.write_all(&[mask])?;
          if mask & bullet::BULLET_F_POS != 0 {
            let (x, y) = b.pos.split();
            let x = Quant::pos_i32(x);
            let y = Quant::pos_i32(y);
            Varint::write_i32(&mut buf, x);
            Varint::write_i32(&mut buf, y);

            let (vx, vy) = b.vel.split();
            buf.write_all(&vx.to_le_bytes())?;
            buf.write_all(&vy.to_le_bytes())?;
          }
          if mask & bullet::BULLET_F_STATIC != 0 {
            buf.write_all(&b.color.to_le_bytes())?;
            buf.write_all(&b.bbox.radius.to_le_bytes())?;
            buf.write_all(&b.bbox.sides.unwrap_or_default().to_le_bytes())?;
            Varint::write_u32(&mut buf, b.owner_id);
          }
        }

        Varint::write_u32(&mut buf, bullets_removed.len() as u32);
        for id in bullets_removed {
          Varint::write_u32(&mut buf, id);
        }

        Varint::write_u32(&mut buf, shapes_updated.len() as u32);
        for (set, s) in shapes_updated {
          let mask = shape::set_to_mask(set);

          Varint::write_u32(&mut buf, s.id);
          buf.write_all(&[mask])?;
          if mask & shape::SHAPE_F_POS != 0 {
            let (x, y) = s.pos.split();
            let x = Quant::pos_i32(x);
            let y = Quant::pos_i32(y);
            Varint::write_i32(&mut buf, x);
            Varint::write_i32(&mut buf, y);

            let (vx, vy) = s.vel.split();
            buf.write_all(&vx.to_le_bytes())?;
            buf.write_all(&vy.to_le_bytes())?;
          }
          if mask & shape::SHAPE_F_ANGLE != 0 {
            let a = Quant::angle_u16(*s.angle);
            buf.write_all(&a.to_le_bytes())?;
          }
          if mask & shape::SHAPE_F_HEALTH != 0 {
            buf.write_all(&s.health.to_le_bytes())?;
            buf.write_all(&s.max_health.actual().to_le_bytes())?;
          }
          if mask & shape::SHAPE_F_STATIC != 0 {
            buf.write_all(&s.color.to_le_bytes())?;
            buf.write_all(&s.bbox.radius.to_le_bytes())?;
            buf.write_all(&s.bbox.sides.unwrap_or_default().to_le_bytes())?;
          }
        }

        Varint::write_u32(&mut buf, shapes_removed.len() as u32);
        for id in shapes_removed {
          Varint::write_u32(&mut buf, id);
        }
      }

      ServerMessage::PlayerJoined { id, name, x, y } => {
        buf.write_all(&[MessageType::PlayerJoined as u8])?;
        Varint::write_u32(&mut buf, id);
        let x = Quant::pos_i32(x);
        let y = Quant::pos_i32(y);
        Varint::write_i32(&mut buf, x);
        Varint::write_i32(&mut buf, y);

        let name_bytes = name.as_bytes();
        buf.write_all(&(name_bytes.len() as u8).to_le_bytes())?;
        buf.write_all(name_bytes)?;
      }

      ServerMessage::PlayerLeft { id } => {
        buf.write_all(&[MessageType::PlayerLeft as u8])?;
        Varint::write_u32(&mut buf, id);
      }

      ServerMessage::Pong { id, tps } => {
        buf.write_all(&[MessageType::Pong as u8])?;
        Varint::write_u32(&mut buf, id);
        buf.write_all(&tps.to_le_bytes())?;
      }

      ServerMessage::Death { killer_id, killer_name, victim_id, victim_name, level, score, kills } => {
        buf.write_all(&[MessageType::Death as u8])?;
        Varint::write_u32(&mut buf, victim_id);
        Varint::write_u32(&mut buf, killer_id);
        buf.write_all(&level.to_le_bytes())?;
        Varint::write_u32(&mut buf, score);
        Varint::write_u32(&mut buf, kills);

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
        Varint::write_u32(&mut buf, msg_bytes.len() as u32);
        buf.write_all(msg_bytes)?;
      }
    }

    Ok(buf)
  }
}
