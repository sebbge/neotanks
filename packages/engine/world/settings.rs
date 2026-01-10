use crate::types::geo::Rect;

pub struct WorldSettings {
  pub max_players: u32,
  pub bounds: Rect,
  pub shapes_per_area: f32,
  pub shape_spawn_rate_per_area: f32,
}
impl WorldSettings {
  pub fn max_shapes(&self, area: f32) -> usize {
    ((area / 1_000_000.0) * self.shapes_per_area) as usize
  }

  pub fn shape_spawn_rate(&self, area: f32) -> f32 {
    1.0 / ((area / 1_000_000.0) * self.shape_spawn_rate_per_area)
  }
}
