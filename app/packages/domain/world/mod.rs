use crate::entity::shapes::{Hexagon, Pentagon, Square, Triangle};
use crate::types::Rect;

use engine::meta::rules::{WorldRules, tree::EvolveTree};
use engine::meta::shape_factory::{Shape, ShapeFactory};
use engine::world::{IdAllocator, WorldManager};
use rand::Rng;

type Odds = (fn() -> Shape, u32);

const FIELD: &[Odds] = &[(Square::spawn, 800), (Triangle::spawn, 160), (Pentagon::spawn, 37), (Hexagon::spawn, 3)];

fn pick(table: &[Odds]) -> Shape {
  let total: u32 = table.iter().map(|(_, w)| w).sum();
  let mut roll = rand::rng().random_range(0..total.max(1));
  for &(spawn, weight) in table {
    if roll < weight {
      return spawn();
    }
    roll -= weight;
  }
  table[0].0()
}

pub fn spawn_shape() -> Shape {
  pick(FIELD)
}

pub use engine::world::World;
pub struct FreeForAll(WorldManager);
impl FreeForAll {
  pub fn new(tanks: EvolveTree, shapes: fn() -> Shape) -> Self {
    let arena = Rect::square(22300.0);
    let rules = WorldRules { max_players: 50, max_shapes: 1000, leaderboard_size: 10 };
    let ids = IdAllocator::new();

    let world = WorldManager::new(arena, rules, tanks, shapes, ids);
    Self(world)
  }

  //
}
impl World for FreeForAll {
  fn get(&self) -> &WorldManager {
    &self.0
  }
  fn get_mut(&mut self) -> &mut WorldManager {
    &mut self.0
  }
}
