use super::Game;
use crate::protocol::output;
use crate::protocol::output::Message;
use domain::entity::tanks::ArenaCloser;
use domain::modes::Teams;
use engine::types::{Angle, Paint, Vec2};
use engine::world::{SimEvent, World};
use std::f32::consts::{SQRT_2, TAU};
use std::sync::atomic::Ordering;

#[derive(Clone, Copy)]
pub(super) enum Phase {
  Open,
  Won(f32),
  Closing,
  Closed(f32),
}

impl Game {
  const CAPTURE_NOTICE: f32 = 7.5;
  const CLOSE_AFTER: f32 = 5.0;
  const RESTART_AFTER: f32 = 10.0;
  const CLOSED_PAINT: Paint = Paint::Rgb(0xFF0000);

  pub(super) fn bases_tick(&mut self) {
    let world = &self.world;
    for event in world.events() {
      let SimEvent::SetTeam { id, team } = *event else { continue };
      let Some(tank) = world.tank(id) else { continue };
      let post = world.bases().iter().find(|b| b.holder == Some(id)).map_or(tank.name.as_str(), |b| b.name);
      let text = match team {
        Some(team) => format!("The {post} is now controlled by {}", Teams::name(team)),
        None => format!("The {post} is being contested"),
      };
      self
        .players
        .broadcast(&output::Notify { text: &text, paint: tank.paint, duration: Self::CAPTURE_NOTICE }.encode());
    }
    if world.bases_version() != self.bases_version {
      self.bases_version = world.bases_version();
      self.players.broadcast(&output::Bases(world.bases()).encode());
    }
  }

  pub(super) fn arena_tick(&mut self, dt: f32) {
    self.phase = match self.phase {
      Phase::Open => {
        let world = &self.world;
        match (world.mode().winner)(world) {
          Some(team) => {
            self.announce(&format!("{} HAS WON THE GAME!", Teams::name(team)), Paint::Team(team));
            Phase::Won(Self::CLOSE_AFTER)
          }
          None => Phase::Open,
        }
      }
      Phase::Won(left) if left > dt => Phase::Won(left - dt),
      Phase::Won(_) => {
        self.close_arena();
        Phase::Closing
      }
      Phase::Closing if self.world.alive_players() == 0 => Phase::Closed(Self::RESTART_AFTER),
      Phase::Closed(left) if left > dt => Phase::Closed(left - dt),
      Phase::Closed(_) => {
        self.restart_arena();
        Phase::Open
      }
      phase => phase,
    };
  }

  fn announce(&self, text: &str, paint: Paint) {
    self.players.broadcast(&output::Notify { text, paint, duration: output::Notify::PINNED }.encode());
  }

  fn close_arena(&mut self) {
    self.announce("Arena closed: No players can join", Self::CLOSED_PAINT);
    self.bots.pause(true);

    let world = &mut self.world;
    world.lock();
    let bounds = *world.bounds();
    let count = (bounds.width().sqrt() / 10.0) as u32;
    let radius = bounds.width() * 0.5 * SQRT_2;
    for i in 0..count {
      let angle = Angle::radians(i as f32 / count as f32 * TAU);
      let pos = bounds.center() + Vec2::from_angle_scaled(angle, radius);
      let id = self.ids.fetch_add(1, Ordering::Relaxed);
      world.place(ArenaCloser::hunting(id, pos, "Arena Closer".to_string()), None);
    }
  }

  fn restart_arena(&mut self) {
    let world = &mut self.world;
    *world = World::new(world.mode());
    world.seed(|| self.ids.fetch_add(1, Ordering::Relaxed));

    self.world_info = output::WorldInfo::new(self.rate.hz() as u8, &self.world);
    self.bases_version = self.world.bases_version();
    self.deaths.clear();
    self.bots.respawn_all();
    self.bots.pause(false);

    self.players.fill_ids(&mut self.player_ids);
    let ids = std::mem::take(&mut self.player_ids);
    for &id in &ids {
      self.greet(id);
    }
    self.player_ids = ids;
  }
}
