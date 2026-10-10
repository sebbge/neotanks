use crate::types::{Rect, Team, Vec2};

#[derive(Default)]
pub struct Visible {
  pub tanks: Vec<u32>,
  pub bullets: Vec<u32>,
  pub shapes: Vec<u32>,
}
impl Visible {
  pub fn keys(&self) -> impl Iterator<Item = GridEntity> + '_ {
    let tanks = self.tanks.iter().map(|&id| GridEntity::Tank(id));
    let shapes = self.shapes.iter().map(|&id| GridEntity::Shape(id));
    let bullets = self.bullets.iter().map(|&id| GridEntity::Bullet(id));
    tanks.chain(shapes).chain(bullets)
  }

  pub fn clear(&mut self) {
    self.tanks.clear();
    self.bullets.clear();
    self.shapes.clear();
  }

  fn dedup(&mut self) {
    for ids in [&mut self.tanks, &mut self.bullets, &mut self.shapes] {
      ids.sort_unstable();
      ids.dedup();
    }
  }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq, Hash)]
pub enum GridEntity {
  Bullet(u32),
  Tank(u32),
  Shape(u32),
  Base(Team),
}

#[derive(Clone, Copy)]
pub struct GridEntry {
  pub entity: GridEntity,
  min_cell: (u16, u16),
}

pub struct SpatialGrid {
  cells: Vec<Vec<GridEntry>>,
  occupied: Vec<u32>,
  cols: u16,
  rows: u16,
  origin: Vec2,
  inv_cell: f32,
}
impl SpatialGrid {
  pub fn new(cell_size: f32, bounds: Rect) -> Self {
    let (min, max) = bounds.split();
    let (w, h) = (max - min).split();
    let cols = ((w / cell_size).ceil() as u16).max(1);
    let rows = ((h / cell_size).ceil() as u16).max(1);
    Self {
      cells: vec![Vec::new(); cols as usize * rows as usize],
      occupied: Vec::new(),
      cols,
      rows,
      origin: min,
      inv_cell: 1.0 / cell_size,
    }
  }

  #[inline]
  fn cell_of(&self, pos: Vec2) -> (u16, u16) {
    let (x, y) = ((pos - self.origin) * self.inv_cell).split();
    let cx = (x.floor().max(0.0) as u32).min(self.cols as u32 - 1) as u16;
    let cy = (y.floor().max(0.0) as u32).min(self.rows as u32 - 1) as u16;
    (cx, cy)
  }

  #[inline]
  fn index(&self, cx: u16, cy: u16) -> usize {
    cy as usize * self.cols as usize + cx as usize
  }

  pub fn clear(&mut self) {
    for &i in &self.occupied {
      self.cells[i as usize].clear();
    }
    self.occupied.clear();
  }

  pub fn add_tank(&mut self, id: u32, pos: Vec2, radius: f32) {
    self.add(GridEntity::Tank(id), pos, radius);
  }

  pub fn add_bullet(&mut self, id: u32, pos: Vec2, radius: f32) {
    self.add(GridEntity::Bullet(id), pos, radius);
  }

  pub fn add_shape(&mut self, id: u32, pos: Vec2, radius: f32) {
    self.add(GridEntity::Shape(id), pos, radius);
  }

  fn add(&mut self, entity: GridEntity, pos: Vec2, radius: f32) {
    let min = self.cell_of(pos - Vec2::splat(radius));
    let max = self.cell_of(pos + Vec2::splat(radius));
    let entry = GridEntry { entity, min_cell: min };

    for cy in min.1..=max.1 {
      for cx in min.0..=max.0 {
        let i = self.index(cx, cy);
        let cell = &mut self.cells[i];
        if cell.is_empty() {
          self.occupied.push(i as u32);
        }
        cell.push(entry);
      }
    }
  }

  fn cells_in(&self, rect: Rect) -> impl Iterator<Item = &[GridEntry]> {
    let (min, max) = rect.split();
    let (min, max) = (self.cell_of(min), self.cell_of(max));
    (min.1..=max.1).flat_map(move |cy| (min.0..=max.0).map(move |cx| self.cells[self.index(cx, cy)].as_slice()))
  }

  pub fn query_into(&self, view_rect: Rect, out: &mut Visible) {
    out.clear();
    for cell in self.cells_in(view_rect) {
      for entry in cell {
        match entry.entity {
          GridEntity::Tank(id) => out.tanks.push(id),
          GridEntity::Bullet(id) => out.bullets.push(id),
          GridEntity::Shape(id) => out.shapes.push(id),
          GridEntity::Base(_) => {}
        }
      }
    }
    out.dedup();
  }

  pub fn any(&self, rect: Rect, mut f: impl FnMut(GridEntity) -> bool) -> bool {
    self.cells_in(rect).flatten().any(|entry| f(entry.entity))
  }

  pub fn for_each_pair(&self, mut f: impl FnMut(GridEntity, GridEntity)) {
    for &i in &self.occupied {
      let cell = &self.cells[i as usize];
      let here = ((i % self.cols as u32) as u16, (i / self.cols as u32) as u16);
      for (a, e1) in cell.iter().enumerate() {
        for e2 in &cell[a + 1..] {
          let shared = (e1.min_cell.0.max(e2.min_cell.0), e1.min_cell.1.max(e2.min_cell.1));
          if shared == here {
            f(e1.entity, e2.entity);
          }
        }
      }
    }
  }
}
