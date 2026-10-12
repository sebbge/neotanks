use crate::entity::shapes::{BigCrasher, Crasher, Hexagon, Pentagon, Square, Triangle};
use engine::meta::rules::WorldRules;
use engine::meta::shape_factory::{Shape, ShapeFactory};
use engine::types::{Rect, Vec2};
use rand::Rng;

mod ffa;
pub use ffa::FFA;
mod teams;
pub use teams::{TEAMS2, TEAMS4, Teams};
mod domination;
pub use domination::DOMINATION;

#[cfg(test)]
mod tests;

type Spawn = fn() -> Shape;

struct ShapeTable(&'static [(Spawn, u32)]);
impl ShapeTable {
  fn pick(&self) -> Shape {
    let total: u32 = self.0.iter().map(|(_, w)| w).sum();
    let mut roll = rand::rng().random_range(0..total.max(1));
    for &(spawn, weight) in self.0 {
      if roll < weight {
        return spawn();
      }
      roll -= weight;
    }
    self.0[0].0()
  }
}

struct Standard;
impl Standard {
  const ARENA: f32 = 22300.0; // u
  const NEST_SIZE: f32 = 0.1; // %
  const CRASHER_ZONE_SIZE: f32 = 0.2; // %

  const FIELD: ShapeTable =
    ShapeTable(&[(Square::spawn, 800), (Triangle::spawn, 160), (Pentagon::spawn, 37), (Hexagon::spawn, 3)]);
  const NEST: ShapeTable = ShapeTable(&[(Pentagon::spawn, 99), (Hexagon::spawn, 1)]);
  const CRASHER_ZONE: ShapeTable = ShapeTable(&[(Crasher::spawn, 80), (BigCrasher::spawn, 20)]);

  const LEVELS: [u32; 50] = [
    0, 3, 10, 20, 35, 55, 80, 111, 148, 193, 245, 306, 377, 459, 552, 657, 776, 911, 1062, 1230, 1419, 1628, 1861,
    2119, 2404, 2719, 3066, 3448, 3868, 4329, 4835, 5389, 5976, 6598, 7258, 7958, 8699, 9485, 10317, 11200, 12136,
    13128, 14180, 15294, 16476, 17728, 19056, 20463, 21955, 23536,
  ];

  const RULES: WorldRules = WorldRules {
    max_players: 50,
    max_shapes: 1000,
    leaderboard_size: 10,
    levels: &Self::LEVELS,
    stat_points_full_until: 36,
    stat_points_every: 2,
    shape_xp_multiplier: 1.0,
    kill_xp_share: 0.66,
    kill_xp_full_from: 45,
    spawn_protection: 15.0,
    regen_delay: 15.0,
    growth_per_level: 0.01,
    slowdown_per_level: 0.015,
    slowdown_until_level: 25,
    own_bullet_collision: false,
    posthumous_bullets: false,
    base_damage: 0.0,
    base_push: 0.0,
    bullet_tank_damage: 1.0,
    leader_arrow: true,
    respawn_curve: 0.9,
  };

  fn shape(pos: Vec2, arena: &Rect) -> Shape {
    let zone = |size: f32| Rect::squarec(arena.center(), arena.width() * size);
    let table = if zone(Self::NEST_SIZE).contains(pos) {
      Self::NEST
    } else if zone(Self::CRASHER_ZONE_SIZE).contains(pos) {
      Self::CRASHER_ZONE
    } else {
      Self::FIELD
    };
    table.pick()
  }
}
