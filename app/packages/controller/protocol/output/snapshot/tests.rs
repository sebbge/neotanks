use super::replicate::Replicate;
use super::track::{Eps, Track};
use super::view::{Focus, Record, SelfSent};
use super::*;
use crate::protocol::{quant::Quant, wire::Reader};
use domain::entity::tanks::mods::BotAI;
use domain::modes::FFA;
use engine::world::{View, WorldCommand};
use rustc_hash::FxHashMap;

const DT: f32 = 1.0 / 25.0;
const PLAYER: u32 = 1;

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
  focus: Option<Focus>,
  vitals: Option<[u32; 4]>,
  radar: Vec<[u8; 2]>,
  leader: Option<[i32; 2]>,
  progress: Option<(u8, u32, u8, u32)>,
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
        let mask = r.var_u32().unwrap() as u16;
        if mask & Record::F_SPAWN != 0 {
          let kind = r.u8().unwrap();
          let mut m = Mirror { kind, track: Track::at(tick), health: 255, level: 0, radius: 0, mid: 0 };
          match kind {
            Tank::KIND => {
              m.mid = r.var_u32().unwrap() as u16;
              r.paint().unwrap();
              r.str8().unwrap();
            }
            Shape::KIND | Bullet::KIND => {
              r.u8().unwrap();
              r.var_u32().unwrap();
              r.paint().unwrap();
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
          r.paint().unwrap();
        }
        if mask & Record::F_TURRET != 0 {
          for _ in 0..r.u8().unwrap() {
            r.var_i32().unwrap();
          }
        }
      }
    }

    if flags & Encoder::SELF != 0 {
      let mask = r.u8().unwrap();
      if mask & SelfSent::S_SLOT != 0 {
        self.self_slot = r.var_u32().unwrap().checked_sub(1);
      }
      if mask & SelfSent::S_FOCUS != 0 {
        self.focus = Focus::decode(r.var_u32().unwrap());
      }
      if mask & SelfSent::S_PROGRESS != 0 {
        self.progress = Some((r.u8().unwrap(), r.var_u32().unwrap(), r.u8().unwrap(), r.var_u32().unwrap()));
      }
      if mask & SelfSent::S_STATS != 0 {
        let n = r.u8().unwrap();
        self.stats = (0..n).map(|_| (r.u8().unwrap(), r.u8().unwrap(), r.u8().unwrap())).collect();
      }
      if mask & SelfSent::S_VIEW != 0 {
        self.fov = Some(r.var_u32().unwrap());
      }
      if mask & SelfSent::S_VITALS != 0 {
        self.vitals = Some([r.var_u32().unwrap(), r.var_u32().unwrap(), r.var_u32().unwrap(), r.var_u32().unwrap()]);
      }
      if mask & SelfSent::S_RADAR != 0 {
        let n = r.var_u32().unwrap();
        self.radar = (0..n).map(|_| [r.u8().unwrap(), r.u8().unwrap()]).collect();
      }
      if mask & SelfSent::S_LEADER != 0 {
        self.leader = (r.u8().unwrap() != 0).then(|| [r.var_i32().unwrap(), r.var_i32().unwrap()]);
      }
    }

    assert!(r.is_empty(), "trailing bytes in snapshot");
  }
}

fn kind_of(key: GridEntity) -> u8 {
  match key {
    GridEntity::Tank(_) => Tank::KIND,
    GridEntity::Shape(_) => Shape::KIND,
    GridEntity::Bullet(_) | GridEntity::Base(_) => Bullet::KIND,
  }
}

fn eps_of(key: GridEntity) -> &'static Eps {
  match key {
    GridEntity::Tank(_) => &Tank::EPS,
    GridEntity::Shape(_) => &Shape::EPS,
    GridEntity::Bullet(_) | GridEntity::Base(_) => &Bullet::EPS,
  }
}

struct Harness {
  world: World,
  tick: u32,
  view: ClientView,
  enc: Encoder,
  client: Client,
  deaths: Vec<(u32, engine::world::Death)>,
  target: Option<GridEntity>,
  spectate: Vec2,
}
impl Harness {
  fn new(bots: u32) -> Self {
    let mut world = World::new(&FFA);
    world.fill_shapes();
    for i in 0..bots {
      let mut bot = world.spawn(100 + i, format!("bot{i}")).unwrap();
      bot.prepend_module(Box::new(BotAI::default()));
      world.handle(WorldCommand::Add { tank: Box::new(bot) });
    }
    let mut h = Self {
      world,
      tick: 0,
      view: ClientView::new(PLAYER),
      enc: Encoder::default(),
      client: Client::default(),
      deaths: Vec::new(),
      target: None,
      spectate: Vec2::ZERO,
    };
    h.spawn_player();
    h
  }

  fn spawn_player(&mut self) {
    let tank = self.world.spawn(PLAYER, String::from("player")).unwrap();
    self.world.handle(WorldCommand::Add { tank: Box::new(tank) });
    self.target = None;
  }

  fn viewpoint(&self) -> Viewpoint {
    let world = &self.world;
    if let Some(t) = world.tank(PLAYER) {
      return Viewpoint { center: t.pos, fov: t.fov.actual(), target: None };
    }
    let center = self.target.and_then(|key| world.entity(key)).map_or(self.spectate, |e| e.pos);
    Viewpoint { center, fov: View::SPECTATE_FOV, target: self.target }
  }

  fn input(&mut self) {
    let phase = (self.tick / 50) % 4;
    let mov = [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, -1.0)][phase as usize];
    let a = self.tick as f32 * 0.05;
    let aim = Vec2::new(a.cos() * 300.0, a.sin() * 300.0);
    let input = WorldCommand::Input { id: PLAYER, mov, aim, left: true, right: false, auto: false };
    self.world.handle(input);
  }

  fn simulate(&mut self) {
    let w = &mut self.world;
    w.fill_shapes();
    w.simulate(DT);
    self.tick += 1;
    self.deaths.clear();
    w.take_deaths(&mut self.deaths);
    for (victim, (tank, killer)) in &self.deaths {
      if *victim == PLAYER {
        self.target = Some(*killer);
        self.spectate = tank.pos;
      }
    }
  }

  fn replicate(&mut self) {
    let before: FxHashMap<u32, (GridEntity, u32)> =
      self.view.records().map(|(slot, r)| (slot, (r.key, r.serial))).collect();

    let viewpoint = self.viewpoint();
    let bytes = self.enc.snapshot(&mut self.view, &self.world, viewpoint, self.tick, DT);
    self.client.apply(&bytes, self.tick);

    let world = &self.world;
    for slot in &self.client.died {
      let (key, serial) = before[slot];
      assert!(world.entity(key).is_none_or(|e| e.serial != serial), "{key:?} flagged dead but alive");
    }
    for slot in &self.client.left {
      let (key, serial) = before[slot];
      assert!(
        world.entity(key).is_some_and(|e| e.serial == serial) || world.vanished(key),
        "{key:?} flagged left but gone"
      );
    }

    self.check();
  }

  fn step(&mut self) {
    self.input();
    self.simulate();
    self.replicate();
  }

  fn check(&mut self) {
    let world = &self.world;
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

    let viewpoint = self.viewpoint();
    if let Some(t) = world.tank(PLAYER) {
      assert_eq!(self.client.progress, Some((t.level, t.xp, t.stat_points, t.kills)));
      let stats: Vec<_> = t.stats.iter().map(|s| (s.id, s.value, s.max)).collect();
      assert_eq!(self.client.stats, stats);
      assert_eq!(self.client.fov, Some(Quant::fov(t.fov.actual())));
      assert_eq!(self.client.vitals, Some(SelfSent::vitals(t, world.rules().regen_delay)));
    } else {
      assert_eq!(self.client.focus, self.view.focus(viewpoint.target));
    }

    let mut visible = Visible::default();
    world.query(View::rect(viewpoint.center, viewpoint.fov), &mut visible);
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
    if h.world.tank(PLAYER).is_none() && h.tick.is_multiple_of(40) {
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
  h.world.handle(WorldCommand::Del { id: PLAYER });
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
  h.world.handle(WorldCommand::Del { id: PLAYER });
  h.spectate = Vec2::ZERO;
  h.simulate();
  h.replicate();
  h.spectate = Vec2::new(9000.0, 9000.0);
  h.simulate();
  h.replicate();
  assert!(!h.client.left.is_empty());
}

#[test]
fn radar_shows_far_own_bullets() {
  let mut h = Harness::new(0);
  let world = &mut h.world;
  world.handle(WorldCommand::Set { id: PLAYER, tweak: engine::world::Tweak::Tank(11) });
  let home = world.tank(PLAYER).unwrap().pos;
  let aim = if home.split().0 > 0.0 { Vec2::new(-4000.0, 0.0) } else { Vec2::new(4000.0, 0.0) };
  world.handle(WorldCommand::Input { id: PLAYER, mov: Vec2::ZERO, aim, left: false, right: false, auto: false });
  for _ in 0..30 * 25 {
    h.simulate();
    h.replicate();
  }

  assert!(!h.client.radar.is_empty(), "far drones never reached the radar");
  let (min, max) = h.world.bounds().split();
  let cell = |c: u8, lo: f32, hi: f32| lo + c as f32 / 255.0 * (hi - lo);
  for &[x, y] in &h.client.radar {
    let pos = Vec2::new(cell(x, min.split().0, max.split().0), cell(y, min.split().1, max.split().1));
    assert!(pos.distance(home) > 2000.0, "radar repeats a bullet that is already in view");
  }
}

#[test]
fn leader_arrow_skips_self() {
  let mut h = Harness::new(3);
  let leader = 101;
  h.world.handle(WorldCommand::Set { id: leader, tweak: engine::world::Tweak::Xp(50_000) });
  for _ in 0..8 {
    h.step();
  }
  let want = Quant::vec(h.world.tank(leader).unwrap().pos);
  let [x, y] = h.client.leader.expect("leader never sent");
  let tol = Quant::pos(200.0);
  assert!((x - want[0]).abs() < tol && (y - want[1]).abs() < tol, "leader arrow at {x},{y}, leader at {want:?}");

  h.world.handle(WorldCommand::Set { id: PLAYER, tweak: engine::world::Tweak::Xp(500_000) });
  for _ in 0..8 {
    h.step();
  }
  assert_eq!(h.client.leader, None, "the leader is pointed at itself");
}

#[test]
fn leader_arrow_needs_max_level() {
  let mut h = Harness::new(3);
  h.world.handle(WorldCommand::Set { id: 101, tweak: engine::world::Tweak::Xp(10_000) });
  for _ in 0..8 {
    h.step();
  }
  assert_eq!(h.client.leader, None, "arrow shown for a leader below level 50");
}
