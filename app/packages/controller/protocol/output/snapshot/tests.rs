use super::replicate::Replicate;
use super::track::{Eps, Track};
use super::view::{Record, SelfSent};
use super::*;
use crate::protocol::{quant::Quant, wire::Reader};
use domain::entity::evolve_tree::EVOLVE_TREE;
use domain::entity::tanks::mods::BotAI;
use domain::world::{FreeForAll, spawn_shape};
use engine::world::{View, World, WorldCommand};
use rustc_hash::FxHashMap;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

const DT: f32 = 1.0 / 25.0;
const PLAYER: u32 = 1;

fn block_on<F: Future>(f: F) -> F::Output {
  let mut f = pin!(f);
  match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
    Poll::Ready(v) => v,
    Poll::Pending => panic!("world futures must not suspend"),
  }
}

#[derive(Clone, Debug, PartialEq)]
struct Mirror {
  kind: u8,
  track: Track,
  health: u8,
  level: u8,
  radius: u32,
  mid: u16,
}

#[derive(Default)]
struct Client {
  slots: FxHashMap<u32, Mirror>,
  self_slot: Option<u32>,
  progress: Option<(u8, u32, u8)>,
  stats: Vec<(u8, u8, u8)>,
  fov: Option<u32>,
  flags: u8,
  resets: u32,
  died: Vec<u32>,
  left: Vec<u32>,
  spawned: Vec<u32>,
}
impl Client {
  fn apply(&mut self, msg: &[u8], tick: u32) {
    let mut r = Reader::new(msg);
    assert_eq!(r.u8(), Some(Encoder::OPCODE));
    assert_eq!(r.u16(), Some(tick as u16));
    let flags = r.u8().unwrap();
    if flags & Encoder::RESET != 0 {
      *self = Client { resets: self.resets + 1, ..Client::default() };
    }
    self.flags = flags;
    self.died.clear();
    self.left.clear();
    self.spawned.clear();

    if flags & Encoder::REMOVALS != 0 {
      for _ in 0..r.var_u32().unwrap() {
        let v = r.var_u32().unwrap();
        let slot = v >> 1;
        assert!(self.slots.remove(&slot).is_some(), "removed unknown slot {slot}");
        if v & 1 == 1 { self.died.push(slot) } else { self.left.push(slot) }
      }
    }

    if flags & Encoder::UPDATES != 0 {
      for _ in 0..r.var_u32().unwrap() {
        let slot = r.var_u32().unwrap();
        let mask = r.u8().unwrap();
        if mask & Record::F_SPAWN != 0 {
          let kind = r.u8().unwrap();
          let mut m = Mirror { kind, track: Track::at(tick), health: 255, level: 0, radius: 0, mid: 0 };
          match kind {
            Tank::KIND => {
              m.mid = r.var_u32().unwrap() as u16;
              r.u24().unwrap();
              r.str8().unwrap();
            }
            Shape::KIND | Bullet::KIND => {
              r.u8().unwrap();
              r.var_u32().unwrap();
              r.u24().unwrap();
            }
            _ => panic!("unknown kind {kind}"),
          }
          assert!(self.slots.insert(slot, m).is_none(), "spawn into occupied slot {slot}");
          self.spawned.push(slot);
        }

        let m = self.slots.get_mut(&slot).expect("update for unknown slot");
        if mask & (Record::F_POS | Record::F_VEL | Record::F_ANGLE) != 0 {
          m.track.rebase(tick);
        }
        if mask & Record::F_POS != 0 {
          m.track.p[0] += r.var_i32().unwrap();
          m.track.p[1] += r.var_i32().unwrap();
        }
        if mask & Record::F_VEL != 0 {
          m.track.v[0] += r.var_i32().unwrap();
          m.track.v[1] += r.var_i32().unwrap();
        }
        if mask & Record::F_ANGLE != 0 {
          m.track.a = (m.track.a as i32 + r.var_i32().unwrap()) as u16;
          if m.kind == Shape::KIND {
            m.track.w += r.var_i32().unwrap();
          }
        }
        if mask & Record::F_HEALTH != 0 {
          m.health = r.u8().unwrap();
        }
        if mask & Record::F_FIRE != 0 {
          assert_ne!(r.var_u32().unwrap(), 0);
        }
        if mask & Record::F_LEVEL != 0 {
          m.level = r.u8().unwrap();
          m.radius = r.var_u32().unwrap();
        }
        if mask & Record::F_MODEL != 0 {
          m.mid = r.var_u32().unwrap() as u16;
        }
      }
    }

    if flags & Encoder::SELF != 0 {
      let mask = r.u8().unwrap();
      if mask & SelfSent::S_SLOT != 0 {
        self.self_slot = r.var_u32().unwrap().checked_sub(1);
      }
      if mask & SelfSent::S_PROGRESS != 0 {
        self.progress = Some((r.u8().unwrap(), r.var_u32().unwrap(), r.u8().unwrap()));
      }
      if mask & SelfSent::S_STATS != 0 {
        let n = r.u8().unwrap();
        self.stats = (0..n).map(|_| (r.u8().unwrap(), r.u8().unwrap(), r.u8().unwrap())).collect();
      }
      if mask & SelfSent::S_VIEW != 0 {
        self.fov = Some(r.var_u32().unwrap());
      }
    }

    assert!(r.is_empty(), "trailing bytes in snapshot");
  }
}

fn kind_of(key: GridEntity) -> u8 {
  match key {
    GridEntity::Tank(_) => Tank::KIND,
    GridEntity::Shape(_) => Shape::KIND,
    GridEntity::Bullet(_) => Bullet::KIND,
  }
}

fn eps_of(key: GridEntity) -> &'static Eps {
  match key {
    GridEntity::Tank(_) => &Tank::EPS,
    GridEntity::Shape(_) => &Shape::EPS,
    GridEntity::Bullet(_) => &Bullet::EPS,
  }
}

struct Harness {
  world: FreeForAll,
  tick: u32,
  view: ClientView,
  enc: Encoder,
  client: Client,
  deaths: Vec<(u32, engine::world::Death)>,
  spectate: Vec2,
}
impl Harness {
  fn new(bots: u32) -> Self {
    let mut world = FreeForAll::new(EVOLVE_TREE, spawn_shape);
    block_on(world.get_mut().fill_shapes());
    for i in 0..bots {
      let mut bot = EVOLVE_TREE.spawn(100 + i, 0, Vec2::ZERO, format!("bot{i}")).unwrap();
      bot.prepend_module(|| Box::new(BotAI::default()));
      block_on(world.get_mut().handle(WorldCommand::Add { tank: Box::new(bot) }));
    }
    let mut h = Self {
      world,
      tick: 0,
      view: ClientView::new(PLAYER),
      enc: Encoder::default(),
      client: Client::default(),
      deaths: Vec::new(),
      spectate: Vec2::ZERO,
    };
    h.spawn_player();
    h
  }

  fn spawn_player(&mut self) {
    let tank = EVOLVE_TREE.spawn(PLAYER, 0, Vec2::ZERO, String::from("player")).unwrap();
    block_on(self.world.get_mut().handle(WorldCommand::Add { tank: Box::new(tank) }));
  }

  fn viewpoint(&self) -> Viewpoint {
    match self.world.get().tank(PLAYER) {
      Some(t) => Viewpoint { center: t.pos, fov: t.fov.actual() },
      None => Viewpoint { center: self.spectate, fov: View::SPECTATE_FOV },
    }
  }

  fn input(&mut self) {
    let phase = (self.tick / 50) % 4;
    let mov = [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, -1.0)][phase as usize];
    let a = self.tick as f32 * 0.05;
    let aim = Vec2::new(a.cos() * 300.0, a.sin() * 300.0);
    block_on(self.world.get_mut().handle(WorldCommand::Input { id: PLAYER, mov, aim, left: true, right: false }));
  }

  fn simulate(&mut self) {
    let w = self.world.get_mut();
    block_on(w.fill_shapes());
    w.simulate(DT);
    self.tick += 1;
    self.deaths.clear();
    w.take_deaths(&mut self.deaths);
    for (victim, (tank, _)) in &self.deaths {
      if *victim == PLAYER {
        self.spectate = tank.pos;
      }
    }
  }

  fn replicate(&mut self) {
    let before: FxHashMap<u32, (GridEntity, u32)> =
      self.view.records().map(|(slot, r)| (slot, (r.key, r.serial))).collect();

    let viewpoint = self.viewpoint();
    let bytes = self.enc.snapshot(&mut self.view, self.world.get(), viewpoint, self.tick, DT);
    self.client.apply(&bytes, self.tick);

    for slot in &self.client.died {
      let (key, serial) = before[slot];
      assert!(self.world.get().entity(key).is_none_or(|e| e.serial != serial), "{key:?} flagged dead but alive");
    }
    for slot in &self.client.left {
      let (key, serial) = before[slot];
      assert!(self.world.get().entity(key).is_some_and(|e| e.serial == serial), "{key:?} flagged left but gone");
    }

    self.check();
  }

  fn step(&mut self) {
    self.input();
    self.simulate();
    self.replicate();
  }

  fn check(&mut self) {
    let world = self.world.get();
    let server: Vec<(u32, &Record)> = self.view.records().collect();
    assert_eq!(server.len(), self.client.slots.len(), "slot count diverged");

    for (slot, rec) in &server {
      let m = self.client.slots.get(slot).unwrap_or_else(|| panic!("client missing slot {slot}"));
      assert_eq!(m.kind, kind_of(rec.key));
      assert_eq!(m.track, rec.track, "track diverged for {:?}", rec.key);
      assert_eq!(m.health, rec.health);
      if m.kind == Tank::KIND {
        assert_eq!((m.level, m.radius, m.mid), (rec.level, rec.radius, rec.mid));
      }
    }
    assert_eq!(self.client.self_slot, self.view.slot_of(GridEntity::Tank(PLAYER)));

    if let Some(t) = world.tank(PLAYER) {
      assert_eq!(self.client.progress, Some((t.level, t.xp, t.stat_points)));
      assert_eq!(self.client.stats, t.stats());
      assert_eq!(self.client.fov, Some(Quant::fov(t.fov.actual())));
    }

    let vp = self.viewpoint();
    let mut visible = Visible::default();
    world.query(View::rect(vp.center, vp.fov), &mut visible);
    for key in visible.keys() {
      let slot = self.view.slot_of(key).unwrap_or_else(|| panic!("visible {key:?} not replicated"));
      let predicted = self.client.slots[&slot].track.pos_at(self.tick);
      let actual = Quant::vec(world.entity(key).unwrap().pos);
      let eps = eps_of(key).pos;
      assert!(
        (actual[0] - predicted[0]).abs() <= eps && (actual[1] - predicted[1]).abs() <= eps,
        "{key:?} drifted: actual {actual:?} predicted {predicted:?}"
      );
    }
  }
}

#[test]
fn client_mirrors_server() {
  let mut h = Harness::new(8);
  for _ in 0..500 {
    if h.world.get().tank(PLAYER).is_none() && h.tick.is_multiple_of(40) {
      h.spawn_player();
    }
    h.step();
  }
}

#[test]
fn reset_rebuilds_state() {
  let mut h = Harness::new(4);
  for _ in 0..30 {
    h.step();
  }
  h.view.request_reset();
  h.step();
  assert_eq!(h.client.resets, 1);
  for _ in 0..30 {
    h.step();
  }
}

#[test]
fn idle_sends_header_only() {
  let mut h = Harness::new(0);
  for _ in 0..10 {
    h.step();
  }
  h.replicate();
  assert_eq!(h.client.flags, 0);
}

#[test]
fn respawn_is_new_entity() {
  let mut h = Harness::new(0);
  for _ in 0..10 {
    h.step();
  }
  let old = h.client.self_slot.expect("player replicated");
  block_on(h.world.get_mut().handle(WorldCommand::Del { id: PLAYER }));
  h.spawn_player();
  h.step();
  assert!(h.client.died.contains(&old));
  let new = h.client.self_slot.expect("respawned player replicated");
  assert!(h.client.spawned.contains(&new));
}

#[test]
fn leaving_view_is_not_death() {
  let mut h = Harness::new(0);
  for _ in 0..5 {
    h.step();
  }
  block_on(h.world.get_mut().handle(WorldCommand::Del { id: PLAYER }));
  h.spectate = Vec2::ZERO;
  h.simulate();
  h.replicate();
  h.spectate = Vec2::new(9000.0, 9000.0);
  h.simulate();
  h.replicate();
  assert!(!h.client.left.is_empty());
}
