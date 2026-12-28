use super::Entities;
use crate::types::{Rect, Tags, Team, Vec2};

#[derive(Clone, Copy)]
pub struct SeenTank {
  pub id: u32,
  pub mid: u16,
  pub team: Option<Team>,
  pub pos: Vec2,
  pub vel: Vec2,
  pub radius: f32,
  pub level: u8,
  pub health: f32,
  pub max_health: f32,
  pub invulnerable: bool,
  pub ranked: bool,
  pub aim: f32,
  pub firing: bool,
}

#[derive(Clone, Copy)]
pub struct SeenShape {
  pub id: u32,
  pub pos: Vec2,
  pub vel: Vec2,
  pub radius: f32,
  pub health: f32,
  pub max_health: f32,
  pub damage: f32,
  pub xp: u32,
}

#[derive(Clone, Copy)]
pub struct SeenBullet {
  pub id: u32,
  pub owner_id: u32,
  pub team: Option<Team>,
  pub pos: Vec2,
  pub vel: Vec2,
  pub radius: f32,
  pub damage: f32,
  pub tags: Tags,
}

trait Located {
  fn pos(&self) -> Vec2;
  fn radius(&self) -> f32;
}
macro_rules! located {
  ($($t:ty),*) => {$(
    impl Located for $t {
      #[inline]
      fn pos(&self) -> Vec2 {
        self.pos
      }
      #[inline]
      fn radius(&self) -> f32 {
        self.radius
      }
    }
  )*};
}
located!(SeenTank, SeenShape, SeenBullet);

#[derive(Default)]
struct Index {
  keys: Vec<u32>,
  starts: Vec<u32>,
  cursor: Vec<u32>,
  order: Vec<u32>,
  max_radius: f32,
}

struct Layer<T> {
  items: Vec<T>,
  index: Index,
}
impl<T> Default for Layer<T> {
  fn default() -> Self {
    Self { items: Vec::new(), index: Index::default() }
  }
}
impl<T: Located> Layer<T> {
  fn fill(&mut self, cells: &Cells, items: impl Iterator<Item = T>) {
    self.items.clear();
    self.items.extend(items);
    cells.index(&self.items, &mut self.index);
  }
}

struct Cells {
  cols: usize,
  rows: usize,
  origin: Vec2,
  inv_cell: f32,
}
impl Cells {
  const SIZE: f32 = 512.0;

  fn new(bounds: Rect) -> Self {
    let (min, max) = bounds.split();
    let (w, h) = (max - min).split();
    let cols = ((w / Self::SIZE).ceil() as usize).max(1);
    let rows = ((h / Self::SIZE).ceil() as usize).max(1);
    Self { cols, rows, origin: min, inv_cell: 1.0 / Self::SIZE }
  }

  #[inline]
  fn coords(&self, pos: Vec2) -> (usize, usize) {
    let (x, y) = ((pos - self.origin) * self.inv_cell).split();
    ((x.floor().max(0.0) as usize).min(self.cols - 1), (y.floor().max(0.0) as usize).min(self.rows - 1))
  }

  fn index<T: Located>(&self, items: &[T], index: &mut Index) {
    let Index { keys, starts, cursor, order, max_radius } = index;
    keys.clear();
    keys.extend(items.iter().map(|item| {
      let (cx, cy) = self.coords(item.pos());
      (cy * self.cols + cx) as u32
    }));

    starts.clear();
    starts.resize(self.cols * self.rows + 1, 0);
    for &k in keys.iter() {
      starts[k as usize + 1] += 1;
    }
    for i in 1..starts.len() {
      starts[i] += starts[i - 1];
    }

    cursor.clone_from(starts);
    order.clear();
    order.resize(items.len(), 0);
    for (i, &k) in keys.iter().enumerate() {
      let slot = &mut cursor[k as usize];
      order[*slot as usize] = i as u32;
      *slot += 1;
    }

    *max_radius = items.iter().map(Located::radius).fold(0.0, f32::max);
  }

  fn query<'a, T: Located>(&'a self, layer: &'a Layer<T>, rect: Rect) -> impl Iterator<Item = &'a T> + 'a {
    let index = &layer.index;
    let pad = Vec2::splat(index.max_radius);
    let (min, max) = rect.split();
    let (x0, y0) = self.coords(min - pad);
    let (x1, y1) = self.coords(max + pad);
    (y0..=y1)
      .flat_map(move |cy| {
        let row = cy * self.cols;
        let range = index.starts[row + x0] as usize..index.starts[row + x1 + 1] as usize;
        index.order[range].iter()
      })
      .map(move |&i| &layer.items[i as usize])
      .filter(move |item| rect.overlaps_circle(item.pos(), item.radius()))
  }
}

pub struct Perception {
  cells: Cells,
  tanks: Layer<SeenTank>,
  shapes: Layer<SeenShape>,
  bullets: Layer<SeenBullet>,
}
impl Perception {
  pub(in crate::world) fn new(bounds: Rect) -> Self {
    Self { cells: Cells::new(bounds), tanks: Layer::default(), shapes: Layer::default(), bullets: Layer::default() }
  }

  pub(in crate::world) fn rebuild(&mut self, entities: &Entities) {
    self.tanks.fill(
      &self.cells,
      entities.tanks.values().filter(|t| !t.traits.ghost).map(|t| SeenTank {
        id: t.id,
        mid: t.mid,
        team: t.team,
        pos: t.pos,
        vel: t.motion(),
        radius: t.bbox.radius,
        level: t.level,
        health: t.health,
        max_health: t.max_health.actual(),
        invulnerable: t.t_invulnerable > 0.0,
        ranked: t.traits.ranked,
        aim: *t.i_angle,
        firing: t.i_mouse.left,
      }),
    );

    self.shapes.fill(
      &self.cells,
      entities.shapes.values().map(|s| SeenShape {
        id: s.id,
        pos: s.pos,
        vel: s.motion(),
        radius: s.bbox.radius,
        health: s.health,
        max_health: s.max_health.actual(),
        damage: s.damage.actual(),
        xp: s.xp,
      }),
    );

    self.bullets.fill(
      &self.cells,
      entities.bullets.values().map(|b| SeenBullet {
        id: b.id,
        owner_id: b.owner_id,
        team: b.team,
        pos: b.pos,
        vel: b.motion(),
        radius: b.bbox.radius,
        damage: b.damage.actual(),
        tags: b.tags,
      }),
    );
  }

  pub fn tanks_in(&self, rect: Rect) -> impl Iterator<Item = &SeenTank> {
    self.cells.query(&self.tanks, rect)
  }

  pub fn shapes_in(&self, rect: Rect) -> impl Iterator<Item = &SeenShape> {
    self.cells.query(&self.shapes, rect)
  }

  pub fn bullets_in(&self, rect: Rect) -> impl Iterator<Item = &SeenBullet> {
    self.cells.query(&self.bullets, rect)
  }
}
