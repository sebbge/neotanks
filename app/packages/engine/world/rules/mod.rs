pub mod defs;
pub mod tree;

mod leaders;
pub use leaders::{LeaderEntry, Leaderboard};

pub struct WorldRules {
  pub max_players: u32,
  pub max_shapes: usize,
  pub leaderboard_size: usize,
}
