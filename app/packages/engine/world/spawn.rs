use super::{GridEntity, World, rules::Base};
use crate::entity::{Shape, Tank};
use crate::types::{Rect, Team, Vec2};

impl World {
  const SHAPE_CLEARANCE: f32 = 60.0;

  pub fn base(&self, team: Team) -> Option<&'static Base> {
    self.mode.bases.iter().find(|b| b.team == team)
  }

  fn team_of(&self, id: u32) -> Option<Team> {
    self.teams.get(&id).copied()
  }

  fn assign_team(&mut self, id: u32) -> Option<&'static Base> {
    if let Some(team) = self.team_of(id) {
      return self.base(team);
    }
    let size = |team: Team| self.teams.values().filter(|&&t| t == team).count();
    let fewest = self.mode.bases.iter().map(|b| size(b.team)).min()?;
    let open: Vec<&'static Base> = self.mode.bases.iter().filter(|b| size(b.team) == fewest).collect();
    use rand::seq::IndexedRandom;
    let base = *open.choose(&mut rand::rng())?;
    self.teams.insert(id, base.team);
    Some(base)
  }

  pub fn spawn(&self, id: u32, name: String) -> Option<Tank> {
    self.mode.tree.spawn_root(id, name)
  }

  pub(super) fn safe_spawn_pos(&self, area: &Rect, entity_radius: f32, outside_bases: bool) -> Vec2 {
    let mut rng = rand::rng();
    let clearance = entity_radius * 2.5;
    let query_half = (clearance + entity_radius).max(256.0);
    let in_base = |p: Vec2| outside_bases && self.mode.bases.iter().any(|b| b.area.overlaps_circle(p, entity_radius));

    let mut fallback = None;
    for _ in 0..50 {
      let point = area.random_point(&mut rng, clearance);
      if in_base(point) {
        continue;
      }
      fallback = Some(point);
      let query_rect = Rect::new(point - Vec2::splat(query_half), point + Vec2::splat(query_half));
      if !self.sim.grid.any(query_rect, |e| matches!(e, GridEntity::Tank(_))) {
        return point;
      }
    }

    fallback.unwrap_or_else(|| area.random_point(&mut rng, clearance))
  }

  pub fn fill_shapes(&mut self) {
    let deficit = self.rules().max_shapes.saturating_sub(self.entities.shapes.len());
    for _ in 0..deficit {
      let pos = self.safe_spawn_pos(&self.arena, Self::SHAPE_CLEARANCE, true);
      let shape = (self.mode.shapes)(pos, &self.arena);
      self.add_shape(shape, pos);
    }
  }
  pub(super) fn add_shape(&mut self, mut shape: Shape, pos: Vec2) {
    if self.entities.shapes.len() >= self.rules().max_shapes {
      return;
    }

    {
      let mut ids = self.ids.lock().unwrap();
      shape.id = ids.alloc();
      shape.serial = ids.next_serial();
    }
    shape.pos = pos;
    shape.prev_pos = shape.pos;
    self.entities.shapes.insert(shape.id, shape);
  }

  pub(super) fn add_tank(&mut self, mut tank: Tank) -> u32 {
    let id = tank.id;

    self.entities.tanks.remove(&id);
    self.entities.bullets.retain(|_, b| b.owner_id != id);
    self.sim.deaths.remove(&id);

    let home = if tank.traits.teams { self.assign_team(id) } else { None };
    if let Some(base) = home {
      tank.set_team(Some(base.team));
    }
    let area = home.map_or(self.arena, |b| b.area);
    tank.pos = self.safe_spawn_pos(&area, tank.bbox.radius, home.is_none());
    tank.prev_pos = tank.pos;
    tank.serial = self.ids.lock().unwrap().next_serial();
    tank.t_invulnerable = self.rules().spawn_protection;
    tank.gain_xp(0, self.rules());

    self.entities.tanks.insert(id, tank);
    // println!("Player {} joined", id);
    id
  }

  pub(super) fn remove_tank(&mut self, id: u32) {
    self.teams.remove(&id);
    self.entities.bullets.retain(|_, b| b.owner_id != id);
    self.sim.deaths.remove(&id);

    self.entities.tanks.remove(&id);
    // println!("Player {} left", id);
  }
}
