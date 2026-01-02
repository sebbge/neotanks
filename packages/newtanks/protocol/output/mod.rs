use super::MessageType;
use super::tools::{Quant, Varint};
use engine::{
  entity::{
    bullet::Bullet,
    shape::Shape,
    tank::{Tank, TankRenDef},
  },
  types::{Id, Rect},
};

use std::io::Write;

mod bitmask;

mod serializer;
use serializer::Serialize;

static WORLD_DELTA_ENCODE_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub enum ServerMessage<'a> {
  Pong,
  PlayerJoined {
    id: Id,
    name: String,
    x: f32,
    y: f32,
  },
  PlayerLeft {
    id: Id,
  },
  Init {
    id: Id,
    bounds: Rect,
    defs: Vec<TankRenDef>,
    tanks: Vec<&'a Tank>,
    bullets: Vec<&'a Bullet>,
    shapes: Vec<&'a Shape>,
  },
  Delta {
    tanks_updated: Vec<(u8, &'a Tank)>,
    tanks_removed: Vec<Id>,
    bullets_updated: Vec<(u8, &'a Bullet)>,
    bullets_removed: Vec<Id>,
    shapes_updated: Vec<(u8, &'a Shape)>,
    shapes_removed: Vec<Id>,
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
          }
          if mask & tank::TANK_F_ANGLE != 0 {
            let a = Quant::angle_u16(*t.angle);
            buf.write_all(&a.to_le_bytes())?;
          }
          if mask & tank::TANK_F_HEALTH != 0 {
            buf.write_all(&t.health.to_le_bytes())?;
            buf.write_all(&t.max_health.actual().to_le_bytes())?;
          }
          if mask & tank::TANK_F_STATS != 0 {
            buf.write_all(&t.fov.to_le_bytes())?;
            buf.write_all(&[t.cannons().len().min(255) as u8])?;
            for cannon in t.cannons().iter().take(255) {
              buf.write_all(&cannon.recoil.to_le_bytes())?;
            }
            buf.write_all(&t.level.to_le_bytes())?;
            Varint::write_u32(&mut buf, t.xp);
            buf.write_all(&[t.stat_points])?;
          }
          if mask & tank::TANK_F_STATIC != 0 {
            buf.write_all(&t.model.to_le_bytes())?;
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
          }
          if mask & bullet::BULLET_F_ANGLE != 0 {
            let a = Quant::angle_u16(*b.angle);
            buf.write_all(&a.to_le_bytes())?;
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

        let world_delta_index = WORLD_DELTA_ENCODE_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let should_log_shapes = world_delta_index == 2;

        Varint::write_u32(&mut buf, shapes_updated.len() as u32);

        let mut shapes_total_bytes: usize = 0;
        let mut shapes_log: Vec<(Id, u8, usize, &'static str)> = Vec::new();
        if should_log_shapes {
          shapes_log.reserve(shapes_updated.len());
        }

        for (set, s) in shapes_updated {
          let mask = shape::set_to_mask(set);
          let start_len = buf.len();

          Varint::write_u32(&mut buf, s.id);
          buf.write_all(&[mask])?;
          if mask & shape::SHAPE_F_POS != 0 {
            let (x, y) = s.pos.split();
            let x = Quant::pos_i32(x);
            let y = Quant::pos_i32(y);
            Varint::write_i32(&mut buf, x);
            Varint::write_i32(&mut buf, y);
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

          let bytes = buf.len() - start_len;
          shapes_total_bytes += bytes;

          if should_log_shapes {
            let fields = match (
              (mask & shape::SHAPE_F_POS) != 0,
              (mask & shape::SHAPE_F_ANGLE) != 0,
              (mask & shape::SHAPE_F_HEALTH) != 0,
              (mask & shape::SHAPE_F_STATIC) != 0,
            ) {
              (true, true, true, true) => "pos|angle|health|max_health|static",
              (true, true, true, false) => "pos|angle|health|max_health",
              (true, true, false, true) => "pos|angle|static",
              (true, false, true, true) => "pos|health|max_health|static",
              (false, true, true, true) => "angle|health|max_health|static",
              (true, true, false, false) => "pos|angle",
              (true, false, true, false) => "pos|health|max_health",
              (true, false, false, true) => "pos|static",
              (false, true, true, false) => "angle|health|max_health",
              (false, true, false, true) => "angle|static",
              (false, false, true, true) => "health|max_health|static",
              (true, false, false, false) => "pos",
              (false, true, false, false) => "angle",
              (false, false, true, false) => "health|max_health",
              (false, false, false, true) => "static",
              (false, false, false, false) => "<none>",
            };

            shapes_log.push((s.id, mask, bytes, fields));
          }
        }

        if should_log_shapes {
          // debug
          eprintln!(
            "[net] WorldDelta shapes_updated: count={} total_bytes={} (id+mask+fields per shape)",
            shapes_log.len(),
            shapes_total_bytes
          );
          for (id, mask, bytes, fields) in shapes_log {
            eprintln!("  - shape id={} bytes={} mask=0x{:02X} fields={}", id, bytes, mask, fields);
          }
        }

        Varint::write_u32(&mut buf, shapes_removed.len() as u32);
        for id in shapes_removed {
          Varint::write_u32(&mut buf, id);
        }
      }

      ServerMessage::Init {
        id,
        bounds,
        defs,
        tanks,
        bullets,
        shapes,
      } => {
        buf.write_all(&[MessageType::Init as u8])?;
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

        // render defs
        buf.write_all(&[defs.len().min(255) as u8])?;
        for def in defs.iter().take(255) {
          // TankRenDef
          buf.write_all(&def.id.to_le_bytes())?;

          // from_mid: Option<Vec<u16>>
          match &def.from_mid {
            None => {
              buf.write_all(&[0u8])?;
            }
            Some(from_mid) => {
              buf.write_all(&[1u8])?;
              let count = from_mid.len().min(255) as u8;
              buf.write_all(&[count])?;
              for mid in from_mid.iter().take(255) {
                buf.write_all(&mid.to_le_bytes())?;
              }
            }
          }

          buf.write_all(&def.bbox.radius.to_le_bytes())?;
          buf.write_all(&def.bbox.sides.unwrap_or_default().to_le_bytes())?;

          buf.write_all(&[def.cannons.len().min(255) as u8])?;
          for c in def.cannons.iter().take(255) {
            // CannonRenDef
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

        // full snapshot in current fov
        Varint::write_u32(&mut buf, tanks.len() as u32);
        for tank in tanks {
          tank.serialize(&mut buf)?;
        }

        Varint::write_u32(&mut buf, bullets.len() as u32);
        for bullet in bullets {
          bullet.serialize(&mut buf)?;
        }

        Varint::write_u32(&mut buf, shapes.len() as u32);
        for shape in shapes {
          shape.serialize(&mut buf)?;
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

      ServerMessage::Pong {} => {
        buf.write_all(&[MessageType::Pong as u8])?;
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
