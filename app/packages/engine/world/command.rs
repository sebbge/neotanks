use super::World;
use crate::entity::{Shape, Tank};
use crate::types::{Team, Vec2};

pub enum WorldCommand {
  Join { id: u32, name: String },
  Add { tank: Box<Tank> },
  Del { id: u32 },
  Stat { id: u32, stat: u8 },
  Evolve { id: u32, mid: u16 },
  Set { id: u32, tweak: Tweak },
  Input { id: u32, mov: Vec2, aim: Vec2, left: bool, right: bool, auto: bool },
  AddShape { shape: Shape },
}

pub enum Tweak {
  Level(u8),
  Xp(u32),
  Tank(u16),
  Health(f32),
  Team(Option<Team>),
}

pub enum WorldEvent {
  Join { id: u32 },
}

impl World {
  pub fn handle(&mut self, cmd: WorldCommand) -> Option<WorldEvent> {
    match cmd {
      WorldCommand::Input { id, mov, aim, left, right, auto } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.input(mov, aim, left, right, auto);
      }
      WorldCommand::AddShape { shape } => {
        let pos = self.safe_spawn_pos(&self.arena, shape.bbox.radius, true);
        self.add_shape(shape, pos);
      }
      WorldCommand::Stat { id, stat } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.upgrade_stat(stat);
      }
      WorldCommand::Evolve { id, mid } => self.evolve(id, mid)?,
      WorldCommand::Set { id, tweak } => self.tweak(id, tweak)?,
      WorldCommand::Join { .. } | WorldCommand::Add { .. } if self.locked => {}
      WorldCommand::Join { id, name } => {
        let tank = self.spawn(id, name)?;
        return Some(self.join(tank));
      }
      WorldCommand::Add { tank } => return Some(self.join(*tank)),
      WorldCommand::Del { id } => self.remove_tank(id),
    }
    None
  }

  fn join(&mut self, tank: Tank) -> WorldEvent {
    WorldEvent::Join { id: self.add_tank(tank) }
  }

  pub(super) fn evolve(&mut self, id: u32, mid: u16) -> Option<()> {
    let tank = self.entities.tanks.get(&id)?;
    let next = self.mode.tree.spawn_from((tank.data.mid, mid), &tank.data)?;
    self.replace(id, next)
  }

  fn replace(&mut self, id: u32, mut next: Tank) -> Option<()> {
    let tank = self.entities.tanks.get_mut(&id)?;
    next.inherit_stats(&tank.stats, &self.mode.rules);
    next.adopt(tank.take_persistent());
    self.entities.tanks.insert(id, next);
    Some(())
  }

  fn tweak(&mut self, id: u32, tweak: Tweak) -> Option<()> {
    let mode = self.mode;
    let tank = self.entities.tanks.get_mut(&id)?;
    match tweak {
      Tweak::Level(level) => tank.set_level(level, &mode.rules),
      Tweak::Xp(xp) => tank.set_xp(xp, &mode.rules),
      Tweak::Health(health) => tank.set_health(health),
      Tweak::Team(team) => {
        if tank.set_team(team) {
          match team {
            Some(team) => self.teams.insert(id, team),
            None => self.teams.remove(&id),
          };
        }
      }
      Tweak::Tank(mid) => {
        let next = mode.tree.morph(mid, &tank.data)?;
        return self.replace(id, next);
      }
    }
    Some(())
  }
}
