use super::Entities;
use crate::{
  entity::{
    bullet::{Bullet, BulletContext},
    shape::{Shape, ShapeContext},
    tank::{Tank, TankContext},
  },
  types::{
    Id,
    geo::{Rect, Vec2},
  },
};

use std::collections::{HashMap, HashSet};

mod grid;
pub use grid::GridEntity;
use grid::SpatialGrid;

mod cache;
use cache::Cache;

mod update;
pub use update::{BulletUpdate, ShapeUpdate, TankUpdate};
use update::{approx_changed, set_bit};

pub type Death = (Tank, GridEntity);
type Deaths = HashMap<Id, Death>;

pub struct Delta {
  pub grid: SpatialGrid,
  pub deaths: Deaths,
  pub cache: Cache,
}
impl Delta {
  pub fn new(cell_size: f32) -> Self {
    Self {
      grid: SpatialGrid::new(cell_size),
      deaths: Deaths::default(),
      cache: Cache::default(),
    }
  }

  pub fn update_and_refill(&mut self, dt: f32, entities: &mut Entities, bounds: &Rect) {
    use crate::entity::base::physics::Updatable;
    self.grid.clear();

    for tank in entities.tanks.values_mut() {
      tank.update(dt, &TankContext { world_bounds: *bounds });
      self.grid.add_tank(tank.id, tank.pos, tank.bbox.radius);
      for bullet in tank.shoot() {
        entities.bullets.insert(bullet.id, bullet);
      }
    }

    for bullet in entities.bullets.values_mut() {
      self.grid.add_bullet(bullet.id, bullet.pos, bullet.bbox.radius);
    }

    for shape in entities.shapes.values_mut() {
      shape.update(dt, &ShapeContext { world_bounds: *bounds });
      self.grid.add_shape(shape.id, shape.pos, shape.bbox.radius);
    }

    entities.bullets.retain(|_, bullet| {
      let owner = entities.tanks.get(&bullet.owner_id);
      if bullet.weak && owner.is_none() {
        return false;
      }

      let ctx = BulletContext {
        i_mouse: owner.map(|t| t.i_mouse.clone()).unwrap_or_default(),
        world_bounds: *bounds,
      };
      bullet.update(dt, &ctx)
    });
  }
  //

  pub async fn build_full<'a>(&self, player_id: Id, entities: &'a Entities) -> FullSnapshot<'a> {
    let camera_pos = if let Some(tank) = entities.tanks.get(&player_id) {
      tank.data.pos
    } else if let Some((_, entity)) = self.deaths.get(&player_id) {
      match entity {
        GridEntity::Tank(id) => entities.tanks.get(id).map(|t| t.pos),
        GridEntity::Shape(id) => entities.shapes.get(id).map(|s| s.pos),
        _ => None,
      }
      .unwrap_or(Vec2::ZERO)
    } else {
      Vec2::ZERO
    };

    let base_width = 2500.0;
    let base_height = 1500.0;
    let scale = if let Some(tank) = entities.tanks.get(&player_id) {
      tank.fov.actual()
    } else {
      1.0
    };

    let half = Vec2::new(base_width / scale * 0.5, base_height / scale * 0.5);
    let view_rect = Rect::new(camera_pos - half, camera_pos + half);

    let visible = self.grid.query(view_rect);

    FullSnapshot {
      tanks: visible.tanks.iter().filter_map(|id| entities.tanks.get(id)).collect(),
      bullets: visible.bullets.iter().filter_map(|id| entities.bullets.get(id)).collect(),
      shapes: visible.shapes.iter().filter_map(|id| entities.shapes.get(id)).collect(),
    }
  }

  pub async fn build_delta<'a>(
    &mut self,
    player_id: Id,
    entities: &'a Entities,
  ) -> (DeltaSnapshot<'a>, Option<(u32, Death)>) {
    let snap = self.build_full(player_id, entities).await;
    let cached = self.cache.entry(player_id).or_default();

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
      self.deaths.remove_entry(&player_id),
    )
  }
  //

  fn diff_tanks<'a>(cache: &mut cache::Cached, tanks: &[&'a Tank]) -> (Vec<(u8, &'a Tank)>, Vec<Id>) {
    let mut updated: Vec<(u8, &'a Tank)> = Vec::with_capacity(tanks.len());
    let mut visible_now: HashSet<Id> = HashSet::with_capacity(tanks.len());

    for t in tanks {
      let id = t.id;
      visible_now.insert(id);

      let (x, y) = t.pos.split();
      let sides = t.bbox.sides.unwrap_or_default();
      let recoils: Vec<f32> = t.cannons.iter().map(|c| c.recoil).collect();
      let cur = cache::CachedTank {
        x,
        y,
        angle: t.angle,
        health: t.health,
        max_health: t.max_health.actual(),
        fov: t.fov.actual(),
        recoils,
        level: t.level,
        xp: t.xp,
        stat_points: t.stat_points,
        model: t.mid,
        color: t.color,
        radius: t.bbox.radius,
        sides,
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

          if approx_changed(*cur.angle, *prev.angle) {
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

          if cur.level != prev.level || cur.xp != prev.xp || cur.stat_points != prev.stat_points {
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

  fn diff_bullets<'a>(cache: &mut cache::Cached, bullets: &[&'a Bullet]) -> (Vec<(u8, &'a Bullet)>, Vec<Id>) {
    let mut updated: Vec<(u8, &'a Bullet)> = Vec::with_capacity(bullets.len());
    let mut visible_now: HashSet<Id> = HashSet::with_capacity(bullets.len());

    for b in bullets {
      let id = b.id;
      visible_now.insert(id);

      let (x, y) = b.pos.split();
      let sides = b.bbox.sides.unwrap_or_default();
      let cur = cache::CachedBullet {
        x,
        y,
        angle: b.angle,
        color: b.color,
        radius: b.bbox.radius,
        sides,
        owner_id: b.owner_id,
      };

      let mut set: u8 = 0;
      match cache.bullets.get(&id) {
        None => {
          set_bit(&mut set, BulletUpdate::Pos as u8);
          set_bit(&mut set, BulletUpdate::Angle as u8);
          set_bit(&mut set, BulletUpdate::Static as u8);
        }
        Some(prev) => {
          if approx_changed(cur.x, prev.x) || approx_changed(cur.y, prev.y) {
            set_bit(&mut set, BulletUpdate::Pos as u8);
          }
          if approx_changed(*cur.angle, *prev.angle) {
            set_bit(&mut set, BulletUpdate::Angle as u8);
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

  fn diff_shapes<'a>(cache: &mut cache::Cached, shapes: &[&'a Shape]) -> (Vec<(u8, &'a Shape)>, Vec<Id>) {
    let mut updated: Vec<(u8, &'a Shape)> = Vec::with_capacity(shapes.len());
    let mut visible_now: HashSet<Id> = HashSet::with_capacity(shapes.len());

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
  pub removed_tanks: Vec<Id>,
  pub removed_bullets: Vec<Id>,
  pub removed_shapes: Vec<Id>,
}
