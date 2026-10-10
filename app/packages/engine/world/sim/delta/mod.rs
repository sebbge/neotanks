use super::{Entities, Step};
use crate::{
  entity::{Bullet, Shape, Tank},
  types::{Rect, Vec2},
};

use std::collections::{HashMap, HashSet};

mod grid;
pub use grid::GridEntity;
use grid::SpatialGrid;

mod cache;
use cache::Cache;
pub use cache::Cached;

mod update;
pub use update::{BulletUpdate, ShapeUpdate, TankUpdate};
use update::{approx_changed, set_bit};

pub type Death = (Tank, GridEntity);
type Deaths = HashMap<u32, Death>;

pub struct Delta {
  pub grid: SpatialGrid,
  pub deaths: Deaths,
  pub cache: Cache,
}
impl Delta {
  pub fn new(cell_size: f32) -> Self {
    Self { grid: SpatialGrid::new(cell_size), deaths: Deaths::default(), cache: Cache::default() }
  }

  pub fn update_and_refill(&mut self, σ: &Step, ids: &crate::Ids, entities: &mut Entities) {
    use crate::entity::Updatable;

    self.grid.clear();

    {
      let tanks = &mut entities.tanks;
      let bullets = &mut entities.bullets;
      for tank in tanks.values_mut() {
        let cached = self.cache.entry(tank.id).or_default();
        tank.update(σ, cached);
        self.grid.add_tank(tank.id, tank.pos, tank.bbox.radius);
        for bullet in tank.shoot(ids) {
          bullets.insert(bullet.id, bullet);
        }
      }
    }

    for bullet in entities.bullets.values_mut() {
      let owner = entities.tanks.get(&bullet.owner_id);
      if bullet.weak && owner.is_none() {
        bullet.health = 0.0;
      }

      let i = owner.map(|t| t.i_mouse).unwrap_or_default();
      bullet.update(σ, &i);
      self.grid.add_bullet(bullet.id, bullet.pos, bullet.bbox.radius);
    }

    for shape in entities.shapes.values_mut() {
      shape.update(σ, &());
      self.grid.add_shape(shape.id, shape.pos, shape.bbox.radius);
    }
  }
  //

  pub fn build_full<'a>(&self, id: u32, entities: &'a Entities) -> FullSnapshot<'a> {
    let camera_pos = if let Some(tank) = entities.tanks.get(&id) {
      tank.data.pos
    } else if let Some((_, entity)) = self.deaths.get(&id) {
      match entity {
        GridEntity::Tank(id) => entities.tanks.get(id).map(|t| t.pos),
        GridEntity::Shape(id) => entities.shapes.get(id).map(|s| s.pos),
        _ => None,
      }
      .unwrap_or(Vec2::ZERO)
    } else {
      Vec2::ZERO
    };

    let base_width = 1920.0;
    let base_height = 1080.0;
    const SYNC_READY_FOV: f32 = 0.37;
    let fov = if let Some(tank) = entities.tanks.get(&id) { tank.fov.actual() } else { SYNC_READY_FOV };

    let half = Vec2::new((base_width / fov) / 1.5, (base_height / fov) / 1.5);
    let view_rect = Rect::new(camera_pos - half, camera_pos + half);

    let visible = self.grid.query(view_rect);

    FullSnapshot {
      tanks: visible
        .tanks
        .iter()
        .filter_map(|id| entities.tanks.get(id))
        .filter(|t| view_rect.overlaps_circle(t.pos, t.bbox.radius))
        .collect(),
      bullets: visible
        .bullets
        .iter()
        .filter_map(|id| entities.bullets.get(id))
        .filter(|b| view_rect.overlaps_circle(b.pos, b.bbox.radius))
        .collect(),
      shapes: visible
        .shapes
        .iter()
        .filter_map(|id| entities.shapes.get(id))
        .filter(|s| view_rect.overlaps_circle(s.pos, s.bbox.radius))
        .collect(),
    }
  }

  pub fn build_delta<'a>(&mut self, id: u32, entities: &'a Entities) -> (DeltaSnapshot<'a>, Option<(u32, Death)>) {
    let snap = self.build_full(id, entities);
    let cached = self.cache.entry(id).or_default();

    let (updated_tanks, removed_tanks) = Delta::diff_tanks(cached, &snap.tanks);
    let (updated_bullets, removed_bullets) = Delta::diff_bullets(cached, &snap.bullets);
    let (updated_shapes, removed_shapes) = Delta::diff_shapes(cached, &snap.shapes);

    (
      DeltaSnapshot {
        tanks: updated_tanks,
        bullets: updated_bullets,
        shapes: updated_shapes,
        removed_tanks,
        removed_bullets,
        removed_shapes,
      },
      self.deaths.remove_entry(&id),
    )
  }
  //

  fn diff_tanks<'a>(cache: &mut cache::Cached, tanks: &[&'a Tank]) -> (Vec<(u8, &'a Tank)>, Vec<u32>) {
    let mut updated: Vec<(u8, &'a Tank)> = Vec::with_capacity(tanks.len());
    let mut visible_now: HashSet<u32> = HashSet::with_capacity(tanks.len());

    for t in tanks {
      let id = t.id;
      visible_now.insert(id);

      let (x, y) = t.pos.split();
      let sides = t.bbox.sides.unwrap_or_default();
      let recoils: Vec<f32> = t.cannons.iter().map(|c| c.recoil).collect();
      let cur = cache::CachedTank {
        x,
        y,
        i_angle: t.i_angle,
        health: t.health,
        max_health: t.max_health.actual(),
        fov: t.fov.actual(),
        recoils,
        level: t.level,
        xp: t.xp,
        stat_points: t.stat_points,
        stats: t.stats(),
        model: t.mid,
        color: t.color,
        radius: t.bbox.radius,
        sides,
        //
      };

      let mut set: u8 = 0;

      match cache.tanks.get(&id) {
        None => {
          set_bit(&mut set, TankUpdate::Pos as u8);
          set_bit(&mut set, TankUpdate::Angle as u8);
          set_bit(&mut set, TankUpdate::Recoils as u8);
          set_bit(&mut set, TankUpdate::Health as u8);
          set_bit(&mut set, TankUpdate::Progress as u8);
          set_bit(&mut set, TankUpdate::Props as u8);
          set_bit(&mut set, TankUpdate::Static as u8);
        }
        Some(prev) => {
          if approx_changed(cur.x, prev.x) || approx_changed(cur.y, prev.y) {
            set_bit(&mut set, TankUpdate::Pos as u8);
          }

          if approx_changed(*cur.i_angle, *prev.i_angle) {
            set_bit(&mut set, TankUpdate::Angle as u8);
          }

          let recoils_changed = cur.recoils.len() != prev.recoils.len()
            || cur.recoils.iter().zip(&prev.recoils).any(|(a, b)| approx_changed(*a, *b));

          if recoils_changed {
            set_bit(&mut set, TankUpdate::Recoils as u8);
          }

          if approx_changed(cur.health, prev.health) {
            set_bit(&mut set, TankUpdate::Health as u8);
          }

          if cur.level != prev.level
            || cur.xp != prev.xp
            || cur.stat_points != prev.stat_points
            || cur.stats != prev.stats
          {
            set_bit(&mut set, TankUpdate::Progress as u8);
          }

          if approx_changed(cur.max_health, prev.max_health) || approx_changed(cur.fov, prev.fov) {
            set_bit(&mut set, TankUpdate::Props as u8);
          }

          if cur.model != prev.model
            || cur.color != prev.color
            || approx_changed(cur.radius, prev.radius)
            || cur.sides != prev.sides
          {
            set_bit(&mut set, TankUpdate::Static as u8);
          }
        }
      }

      if set != 0 {
        updated.push((set, t));
      }

      cache.tanks.insert(id, cur);
    }

    let mut removed = Vec::new();
    cache.tanks.retain(|id, _| {
      if visible_now.contains(id) {
        true
      } else {
        removed.push(*id);
        false
      }
    });

    (updated, removed)
  }

  fn diff_bullets<'a>(cache: &mut cache::Cached, bullets: &[&'a Bullet]) -> (Vec<(u8, &'a Bullet)>, Vec<u32>) {
    let mut updated: Vec<(u8, &'a Bullet)> = Vec::with_capacity(bullets.len());
    let mut visible_now: HashSet<u32> = HashSet::with_capacity(bullets.len());

    for b in bullets {
      let id = b.id;
      visible_now.insert(id);

      let (x, y) = b.pos.split();
      let sides = b.bbox.sides.unwrap_or_default();
      let cur = cache::CachedBullet {
        x,
        y,
        color: b.color,
        radius: b.bbox.radius,
        sides,
        owner_id: b.owner_id,
        damage: b.damage.actual(),
      };

      let mut set: u8 = 0;
      match cache.bullets.get(&id) {
        None => {
          set_bit(&mut set, BulletUpdate::Pos as u8);
          set_bit(&mut set, BulletUpdate::Static as u8);
        }
        Some(prev) => {
          if approx_changed(cur.x, prev.x) || approx_changed(cur.y, prev.y) {
            set_bit(&mut set, BulletUpdate::Pos as u8);
          }

          if cur.color != prev.color
            || approx_changed(cur.radius, prev.radius)
            || cur.sides != prev.sides
            || cur.owner_id != prev.owner_id
          {
            set_bit(&mut set, BulletUpdate::Static as u8);
          }
        }
      }

      if set != 0 {
        updated.push((set, *b));
      }

      cache.bullets.insert(id, cur);
    }

    let mut removed = Vec::new();
    cache.bullets.retain(|id, _| {
      if visible_now.contains(id) {
        true
      } else {
        removed.push(*id);
        false
      }
    });

    (updated, removed)
  }

  fn diff_shapes<'a>(cache: &mut cache::Cached, shapes: &[&'a Shape]) -> (Vec<(u8, &'a Shape)>, Vec<u32>) {
    let mut updated: Vec<(u8, &'a Shape)> = Vec::with_capacity(shapes.len());
    let mut visible_now: HashSet<u32> = HashSet::with_capacity(shapes.len());

    for s in shapes {
      let id = s.id;
      visible_now.insert(id);

      let (x, y) = s.pos.split();
      let sides = s.bbox.sides.unwrap_or_default();
      let cur = cache::CachedShape {
        x,
        y,
        angle: s.angle,
        health: s.health,
        max_health: s.max_health.actual(),
        color: s.color,
        radius: s.bbox.radius,
        sides,
        //
        xp: s.xp,
      };

      let mut set: u8 = 0;
      match cache.shapes.get(&id) {
        None => {
          set_bit(&mut set, ShapeUpdate::Pos as u8);
          set_bit(&mut set, ShapeUpdate::Angle as u8);
          set_bit(&mut set, ShapeUpdate::Health as u8);
          set_bit(&mut set, ShapeUpdate::Static as u8);
        }
        Some(prev) => {
          if approx_changed(cur.x, prev.x) || approx_changed(cur.y, prev.y) {
            set_bit(&mut set, ShapeUpdate::Pos as u8);
          }
          // slow shape rotation -> detect smaller changes
          if (*cur.angle - *prev.angle).abs() > 0.0001 {
            set_bit(&mut set, ShapeUpdate::Angle as u8);
          }
          if approx_changed(cur.health, prev.health) || approx_changed(cur.max_health, prev.max_health) {
            set_bit(&mut set, ShapeUpdate::Health as u8);
          }
          if cur.color != prev.color || approx_changed(cur.radius, prev.radius) || cur.sides != prev.sides {
            set_bit(&mut set, ShapeUpdate::Static as u8);
          }
        }
      }

      if set != 0 {
        updated.push((set, *s));
      }

      cache.shapes.insert(id, cur);
    }

    let mut removed = Vec::new();
    cache.shapes.retain(|id, _| {
      if visible_now.contains(id) {
        true
      } else {
        removed.push(*id);
        false
      }
    });

    (updated, removed)
  }
}

pub struct FullSnapshot<'a> {
  pub tanks: Vec<&'a Tank>,
  pub bullets: Vec<&'a Bullet>,
  pub shapes: Vec<&'a Shape>,
}

pub struct DeltaSnapshot<'a> {
  pub tanks: Vec<(u8, &'a Tank)>,
  pub bullets: Vec<(u8, &'a Bullet)>,
  pub shapes: Vec<(u8, &'a Shape)>,
  pub removed_tanks: Vec<u32>,
  pub removed_bullets: Vec<u32>,
  pub removed_shapes: Vec<u32>,
}
