use crate::types::{
  Id, Radius,
  geo::{Rect, Vec2},
};
use std::collections::{HashMap, HashSet};

#[derive(PartialEq, Eq, Hash)]
struct Cell(i32, i32);
impl Cell {
  #[inline]
  fn from_pos(cell_size: f32, pos: Vec2) -> Self {
    let (x, y) = (pos * (1.0 / cell_size)).split();
    Self(x.floor() as i32, y.floor() as i32)
  }
}

pub struct Visible {
  pub tanks: Vec<Id>,
  pub bullets: Vec<Id>,
  pub shapes: Vec<Id>,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GridEntity {
  Tank(Id),
  Bullet(Id),
  Shape(Id),
}

pub struct SpatialGrid {
  cells: HashMap<Cell, Vec<GridEntity>>,
  cell_size: f32,
}
impl SpatialGrid {
  pub fn new(cell_size: f32) -> Self {
    Self {
      cells: HashMap::new(),
      cell_size,
    }
  }
  pub fn clear(&mut self) {
    self.cells.clear();
  }

  pub fn add_tank(&mut self, id: Id, pos: Vec2, radius: Radius) {
    self.add(GridEntity::Tank(id), pos, radius);
  }

  pub fn add_bullet(&mut self, id: Id, pos: Vec2, radius: Radius) {
    self.add(GridEntity::Bullet(id), pos, radius);
  }

  pub fn add_shape(&mut self, id: Id, pos: Vec2, radius: Radius) {
    self.add(GridEntity::Shape(id), pos, radius);
  }

  fn add(&mut self, entity: GridEntity, pos: Vec2, radius: Radius) {
    let min = pos - Vec2::splat(radius);
    let max = pos + Vec2::splat(radius);

    let min_cell = Cell::from_pos(self.cell_size, min);
    let max_cell = Cell::from_pos(self.cell_size, max);

    for x in min_cell.0..=max_cell.0 {
      for y in min_cell.1..=max_cell.1 {
        self.cells.entry(Cell(x, y)).or_default().push(entity);
      }
    }
  }

  pub fn query(&self, view_rect: Rect) -> Visible {
    let mut out = Visible {
      tanks: Vec::new(),
      bullets: Vec::new(),
      shapes: Vec::new(),
    };
    let mut seen_tanks = HashSet::new();
    let mut seen_bullets = HashSet::new();
    let mut seen_shapes = HashSet::new();

    let (min, max) = view_rect.split();
    let min_cell = Cell::from_pos(self.cell_size, min);
    let max_cell = Cell::from_pos(self.cell_size, max);

    for x in min_cell.0..=max_cell.0 {
      for y in min_cell.1..=max_cell.1 {
        if let Some(entities) = self.cells.get(&Cell(x, y)) {
          for entity in entities {
            match entity {
              GridEntity::Tank(id) => {
                if seen_tanks.insert(*id) {
                  out.tanks.push(*id)
                }
              }
              GridEntity::Bullet(id) => {
                if seen_bullets.insert(*id) {
                  out.bullets.push(*id)
                }
              }
              GridEntity::Shape(id) => {
                if seen_shapes.insert(*id) {
                  out.shapes.push(*id)
                }
              }
            }
          }
        }
      }
    }

    out
  }

  pub fn cells(&self) -> impl Iterator<Item = &Vec<GridEntity>> {
    self.cells.values()
  }
}
