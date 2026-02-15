use crate::types::{
  Id, ModelId, MouseInput,
  geo::{Angle, Radians, Rect, Vec2},
};
use crate::{
  entity::{
    bullet::Bullet,
    shape::Shape,
    tank::{Tank, TankRenDef},
  },
  tree::EvolveTree,
};

mod settings;
pub use settings::WorldSettings;

mod sim;
pub use sim::{BulletUpdate, ShapeUpdate, TankUpdate};

pub struct World {
  pub settings: WorldSettings,
  bounds: Rect,
  tree: &'static EvolveTree,

  entities: Entities,
  sim: sim::Sim,
}
impl World {
  pub fn new(settings: WorldSettings, bounds: Rect, tree: &'static EvolveTree) -> Self {
    Self {
      settings,
      bounds,
      tree,
      entities: Entities::default(),
      sim: sim::Sim::new(128.0),
    }
  }

  fn add_shape(&mut self, mut shape: Shape) {
    if self.entities.shapes.len() >= self.settings.max_shapes(self.bounds.area()) {
      return;
    }

    shape.id = self.entities.sid.next();
    shape.pos = self.safe_spawn_pos(shape.bbox.radius);
    self.entities.shapes.insert(shape.id, shape);
  }

  fn add_tank(&mut self, mut tank: Tank) -> (Id, String, Vec2) {
    self.sim.delta.deaths.remove(&tank.id);

    tank.pos = self.safe_spawn_pos(tank.bbox.radius);

    let id = tank.id;
    let name = tank.name.clone();
    let pos = tank.pos;
    self.entities.tanks.insert(tank.id, tank);
    println!("Player {} joined", id);
    (id, name, pos)
  }

  fn remove_tank(&mut self, id: u32) -> Option<Tank> {
    self.entities.bullets.retain(|_, b| b.owner_id != id);
    println!("Player {} left", id);
    self.entities.tanks.remove(&id)
  }

  fn safe_spawn_pos(&self, entity_radius: f32) -> Vec2 {
    let mut rng = rand::rng();
    let clearance = entity_radius * 2.5;

    for _ in 0..50 {
      let point = self.bounds.random_point(&mut rng, clearance);

      let mut is_safe = true;

      for tank in self.entities.tanks.values() {
        let min_dist = entity_radius + tank.bbox.radius + clearance;
        let min_dist2 = min_dist * min_dist;

        if point.distance_squared(tank.pos) < min_dist2 {
          is_safe = false;
          break;
        }
      }

      if is_safe {
        for shape in self.entities.shapes.values() {
          let min_dist = entity_radius + shape.bbox.radius + clearance;
          let min_dist2 = min_dist * min_dist;

          if point.distance_squared(shape.pos) < min_dist2 {
            is_safe = false;
            break;
          }
        }
      }

      if is_safe {
        return point;
      }
    }

    self.bounds.random_point(&mut rng, clearance) //fb
  }
  //

  pub async fn handle(&mut self, cmd: Command) -> Option<WorldEvent> {
    match cmd {
      Command::Input {
        id,
        mov: pos,
        angle,
        mouse,
      } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.input(pos, angle, mouse);
      }
      Command::AddShape { shape } => self.add_shape(shape),
      Command::Stat { id, stat } => {
        let tank = self.entities.tanks.get_mut(&id)?;
        tank.upgrade_stat(stat);
      }
      Command::Evolve { id, mid } => {
        let tank = self.entities.tanks.get(&id)?;
        let next = self.tree.spawn_from((tank.data.mid, mid), &tank.data)?;
        self.entities.tanks.insert(id, next);
      }
      Command::Add { tank } => {
        let (id, name, pos) = self.add_tank(tank);
        let (x, y) = pos.split();
        let e = WorldEvent::Join { id, name, x, y };
        return Some(e);
      }
      Command::Connect { id } => {
        return Some(WorldEvent::Connect { id });
      }
      Command::Del { id } => {
        let tank = self.remove_tank(id)?;
        let name = tank.data.name;
        let e = WorldEvent::Leave { id, name };
        return Some(e);
      }
    }
    None
  }

  pub fn simulate(&mut self, dt: f32) {
    self.sim.simulate(dt, &mut self.entities, &self.bounds)
  }

  pub async fn build_full(&mut self, player_id: Id) -> sim::FullSnapshot<'_> {
    self.sim.delta.build_full(player_id, &self.entities).await
  }

  pub async fn build_delta(&mut self, player_id: Id) -> (sim::DeltaSnapshot<'_>, Option<(Id, sim::Death)>) {
    self.sim.delta.build_delta(player_id, &self.entities).await
  }

  pub fn remove_cache(&mut self, player_id: Id) {
    self.sim.delta.cache.remove(&player_id);
  }

  pub fn resolve_death(&self, death: (Id, sim::Death)) -> Option<(Id, String, Id, String, u8, u32, u32)> {
    let (victim_id, (victim, killer)) = death;

    let (killer_id, killer_name) = match killer {
      sim::GridEntity::Tank(id) => {
        let tank = self.entities.tanks.get(&id)?;
        (tank.id, tank.name.clone())
      }
      sim::GridEntity::Shape(id) => {
        let shape = self.entities.shapes.get(&id)?;
        (shape.id, shape.name.clone())
      }
      sim::GridEntity::Bullet(id) => {
        let owner_id = self.entities.bullets.get(&id).map(|b| b.owner_id)?;
        let tank = self.entities.tanks.get(&owner_id)?;
        (tank.id, tank.name.clone())
      }
    };

    Some((killer_id, killer_name, victim_id, victim.name.clone(), victim.level, victim.xp, victim.kills))
  }

  //

  pub fn get_render_defs(&self) -> Vec<TankRenDef> {
    self.tree.render_defs()
  }
  pub fn get_bounds(&self) -> &Rect {
    &self.bounds
  }
}

pub enum Command {
  Connect {
    id: Id,
  },
  Add {
    tank: Tank,
  },
  Del {
    id: Id,
  },
  Stat {
    id: Id,
    stat: u8,
  },
  Evolve {
    id: Id,
    mid: ModelId,
  },
  Input {
    id: Id,
    mov: Vec2,
    angle: Angle<Radians>,
    mouse: MouseInput,
  },
  AddShape {
    shape: Shape,
  },
}

pub enum WorldEvent {
  Connect { id: u32 },
  Join { id: u32, name: String, x: f32, y: f32 },
  Leave { id: u32, name: String },
}

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
#[derive(Default)]
pub struct EntityId(AtomicU32);
impl EntityId {
  pub fn next(&self) -> u32 {
    self.0.fetch_add(1, Ordering::Relaxed)
  }
}

#[derive(Default)]
struct Entities {
  tanks: HashMap<Id, Tank>,

  bid: EntityId,
  bullets: HashMap<Id, Bullet>,

  sid: EntityId,
  shapes: HashMap<Id, Shape>,
}
