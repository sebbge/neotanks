use super::Entities;
use crate::{
  entity::{
    bullet::{Bullet, Context},
    shape::Shape,
    tank::Tank,
  },
  types::{Id, Rect, Vec2},
};
use std::collections::HashSet;

mod grid;
pub use grid::Entity;
use grid::SpatialGrid;

mod cache;
use cache::Cache;

pub type Death = (Id, Entity);
type Deaths = std::collections::HashMap<Id, Entity>;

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

  /// update all entities and fill the grid
  pub fn update_and_refill(&mut self, dt: f32, entities: &mut Entities, bounds: &Rect) {
    self.grid.clear();

    for tank in entities.tanks.values_mut() {
      tank.update(dt, bounds);
      self.grid.add_tank(tank.id, tank.pos, tank.bbox.radius);
      for bullet in tank.shoot() {
        entities.bullets.insert(bullet.id, bullet);
      }
    }

    for bullet in entities.bullets.values_mut() {
      self.grid.add_bullet(bullet.id, bullet.pos, bullet.bbox.radius);
    }

    for shape in entities.shapes.values_mut() {
      shape.update(dt, bounds);
      self.grid.add_shape(shape.id, shape.pos, shape.bbox.radius);
    }

    entities.bullets.retain(|_, bullet| {
      let ctx = Context {
        cursor: Vec2::ZERO, // TODO
        world_bounds: *bounds,
      };
      bullet.update(dt, &ctx)
    });
  }

  //
  pub async fn build_full<'a>(&self, player_id: Id, entities: &'a Entities) -> FullSnapshot<'a> {
    let camera_pos = if let Some(tank) = entities.tanks.get(&player_id) {
      tank.data.pos
    } else if let Some(entity) = self.deaths.get(&player_id) {
      match entity {
        Entity::Tank(id) => entities.tanks.get(id).map(|t| t.pos),
        Entity::Shape(id) => entities.shapes.get(id).map(|s| s.pos),
        _ => None,
      }
      .unwrap_or(Vec2::ZERO)
    } else {
      Vec2::ZERO
    };

    let base_width = 2500.0;
    let base_height = 1500.0;
    let scale = if let Some(tank) = entities.tanks.get(&player_id) {
      tank.fov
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

  pub async fn build_delta<'a>(&mut self, player_id: Id, entities: &'a Entities) -> (DeltaSnapshot<'a>, Option<Death>) {
    // if !self.views.contains_key(&player_id) {
    //   continue;
    // }

    let snap = self.build_full(player_id, entities).await;
    let cached = self.cache.entry(player_id).or_default();

    let (updated_tanks, removed_tanks) = Delta::diff_tanks(cached, &snap.tanks);
    let (updated_bullets, removed_bullets) = Delta::diff_bullets(cached, &snap.bullets);
    let (updated_shapes, removed_shapes) = Delta::diff_shapes(cached, &snap.shapes);

    (
      DeltaSnapshot {
        updated_tanks,
        updated_bullets,
        updated_shapes,
        removed_tanks,
        removed_bullets,
        removed_shapes,
      },
      self.deaths.remove_entry(&player_id),
    )
  }
  //

  fn diff_tanks<'a>(cache: &mut cache::View, tanks: &[&'a Tank]) -> (Vec<(u8, &'a Tank)>, Vec<Id>) {
    let mut updated: Vec<(u8, &'a Tank)> = Vec::with_capacity(tanks.len());
    let mut visible_now: HashSet<Id> = HashSet::with_capacity(tanks.len());

    for t in tanks {
      let id = t.id;
      visible_now.insert(id);

      let (x, y) = t.pos.split();
      let sides = t.bbox.sides.unwrap_or_default();
      let recoil: f32 = t.cannons.iter().map(|c| c.recoil).fold(0.0_f32, |a, b| a.max(b));
      let cur = cache::Tank {
        x,
        y,
        angle: t.angle,
        health: t.health,
        max_health: t.max_health.actual(),
        fov: t.fov,
        recoil,
        level: t.level,
        xp: t.xp,
        stat_points: t.stat_points,
        model: t.model,
        color: t.color,
        radius: t.bbox.radius,
        sides,
      };

      let mut set: u8 = 0;

      match cache.tanks.get(&id) {
        None => {
          set_bit(&mut set, TankUpdate::Pos as u8);
          set_bit(&mut set, TankUpdate::Angle as u8);
          set_bit(&mut set, TankUpdate::Health as u8);
          set_bit(&mut set, TankUpdate::Stats as u8);
          set_bit(&mut set, TankUpdate::Static as u8);
        }
        Some(prev) => {
          if approx_changed(cur.x, prev.x) || approx_changed(cur.y, prev.y) {
            set_bit(&mut set, TankUpdate::Pos as u8);
          }

          if approx_changed(cur.angle, prev.angle) {
            set_bit(&mut set, TankUpdate::Angle as u8);
          }

          if approx_changed(cur.health, prev.health) || approx_changed(cur.max_health, prev.max_health) {
            set_bit(&mut set, TankUpdate::Health as u8);
          }

          if approx_changed(cur.fov, prev.fov)
            || approx_changed(cur.recoil, prev.recoil)
            || cur.level != prev.level
            || cur.xp != prev.xp
            || cur.stat_points != prev.stat_points
          {
            set_bit(&mut set, TankUpdate::Stats as u8);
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

  fn diff_bullets<'a>(cache: &mut cache::View, bullets: &[&'a Bullet]) -> (Vec<(u8, &'a Bullet)>, Vec<Id>) {
    let mut updated: Vec<(u8, &'a Bullet)> = Vec::with_capacity(bullets.len());
    let mut visible_now: HashSet<Id> = HashSet::with_capacity(bullets.len());

    for b in bullets {
      let id = b.id;
      visible_now.insert(id);

      let (x, y) = b.pos.split();
      let sides = b.bbox.sides.unwrap_or_default();
      let cur = cache::Bullet {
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
          if approx_changed(cur.angle, prev.angle) {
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

  fn diff_shapes<'a>(cache: &mut cache::View, shapes: &[&'a Shape]) -> (Vec<(u8, &'a Shape)>, Vec<Id>) {
    let mut updated: Vec<(u8, &'a Shape)> = Vec::with_capacity(shapes.len());
    let mut visible_now: HashSet<Id> = HashSet::with_capacity(shapes.len());

    for s in shapes {
      let id = s.id;
      visible_now.insert(id);

      let (x, y) = s.pos.split();
      let sides = s.bbox.sides.unwrap_or_default();
      let cur = cache::Shape {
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
          if approx_changed(cur.angle, prev.angle) {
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
  pub updated_tanks: Vec<(u8, &'a Tank)>,
  pub updated_bullets: Vec<(u8, &'a Bullet)>,
  pub updated_shapes: Vec<(u8, &'a Shape)>,
  pub removed_tanks: Vec<Id>,
  pub removed_bullets: Vec<Id>,
  pub removed_shapes: Vec<Id>,
}

fn approx_changed(a: f32, b: f32) -> bool {
  (a - b).abs() > 0.001
}

#[repr(u8)]
pub enum TankUpdate {
  Pos = 0,
  Angle = 1,
  Health = 2,
  Stats = 3,
  Static = 4,
}

#[repr(u8)]
pub enum BulletUpdate {
  Pos,
  Angle,
  Static,
}

#[repr(u8)]
pub enum ShapeUpdate {
  Pos,
  Angle,
  Health,
  Static,
}

#[inline]
fn set_bit(set: &mut u8, u: u8) {
  *set |= 1 << u;
}
