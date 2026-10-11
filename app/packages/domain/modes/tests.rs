use super::{Standard, TEAMS2, TEAMS4};
use crate::entity::evolve_tree::EVOLVE_TREE;
use crate::entity::shapes::{Crasher, Square};
use crate::entity::tanks::mods::stat;
use crate::entity::tanks::{ArenaCloser, Basic, Overseer};
use engine::meta::rules::{GameMode, Layout, WorldRules};
use engine::meta::shape_factory::ShapeFactory;
use engine::meta::tank_factory::TankFactory;
use engine::types::{Team, Vec2};
use engine::world::{GridEntity, SimEvent, Tweak, Visible, World, WorldCommand};
use std::collections::HashSet;

const DT: f32 = 1.0 / 25.0;
const TPS: u32 = 25;
const PLAYER: u32 = 1;

static DRONE_PEN: GameMode = GameMode {
  name: "drones",
  arena: 6000.0,
  bots: 0,
  rules: WorldRules { max_shapes: 0, ..Standard::RULES },
  tree: &EVOLVE_TREE,
  shapes: |_, _| Square::spawn(),
  layout: Layout::default,
  winner: GameMode::no_winner,
};

static CRASHER_PEN: GameMode = GameMode {
  name: "crashers",
  arena: 3000.0,
  bots: 0,
  rules: WorldRules { max_shapes: 3, ..Standard::RULES },
  tree: &EVOLVE_TREE,
  shapes: |_, _| Crasher::spawn(),
  layout: Layout::default,
  winner: GameMode::no_winner,
};

fn join(world: &mut World, id: u32) {
  world.handle(WorldCommand::Join { id, name: String::new() });
}

fn morph(world: &mut World, mid: u16) {
  world.handle(WorldCommand::Set { id: PLAYER, tweak: Tweak::Tank(mid) });
}

fn input(world: &mut World, mov: Vec2, aim: Vec2, auto: bool) {
  world.handle(WorldCommand::Input { id: PLAYER, mov, aim, left: false, right: false, auto });
}

fn home_of(world: &World, id: u32) -> (Team, bool) {
  let tank = world.tank(id).unwrap();
  let team = tank.team.unwrap();
  (team, world.home(team).unwrap().area.contains(tank.pos))
}

#[test]
fn teams_are_balanced_and_spawn_at_home() {
  let mut world = World::new(&TEAMS4);
  for id in 1..=4 {
    join(&mut world, id);
  }
  let homes: Vec<_> = (1..=4).map(|id| home_of(&world, id)).collect();
  let teams: HashSet<Team> = homes.iter().map(|&(team, _)| team).collect();
  assert_eq!(teams.len(), 4, "one player per team");
  assert!(homes.iter().all(|&(_, home)| home), "every player spawns inside its base");

  let (team, _) = home_of(&world, 2);
  join(&mut world, 2);
  assert_eq!(home_of(&world, 2), (team, true), "respawns keep the team");

  world.handle(WorldCommand::Del { id: 2 });
  join(&mut world, 9);
  assert_eq!(home_of(&world, 9).0, team, "newcomers fill the emptiest team");
}

#[test]
fn shapes_never_spawn_inside_bases() {
  let mut world = World::new(&TEAMS2);
  world.fill_shapes();
  world.simulate(DT);
  let mut seen = Visible::default();
  world.query(*world.bounds(), &mut seen);
  assert!(seen.shapes.len() > 500);
  for shape in seen.shapes.iter().filter_map(|&id| world.shape(id)) {
    let inside = world.bases().iter().any(|b| b.area.overlaps_circle(shape.pos, shape.bbox.radius));
    assert!(!inside, "shape spawned inside a base");
  }
}

#[test]
fn losing_stats_refunds_their_points() {
  let mut world = World::new(&DRONE_PEN);
  join(&mut world, PLAYER);
  world.handle(WorldCommand::Set { id: PLAYER, tweak: Tweak::Level(20) });
  for stat in [stat::RELOAD, stat::RELOAD, stat::DAMAGE, stat::PENETRATION, stat::SPEED] {
    world.handle(WorldCommand::Stat { id: PLAYER, stat });
  }
  let full = world.rules().stat_points(20);
  assert_eq!(world.tank(PLAYER).unwrap().stat_points, full - 5);

  morph(&mut world, ArenaCloser::MODEL.mid);
  assert_eq!(world.tank(PLAYER).unwrap().stat_points, 0);
  morph(&mut world, Basic::MODEL.mid);

  let basic = world.tank(PLAYER).unwrap();
  assert_eq!((basic.level, basic.stat_points), (20, full));
  assert!(basic.stats.iter().all(|s| s.value == 0));
}

#[test]
fn drones_die_when_their_tank_changes_class() {
  let mut world = World::new(&DRONE_PEN);
  join(&mut world, PLAYER);
  morph(&mut world, Overseer::MODEL.mid);
  input(&mut world, Vec2::ZERO, Vec2::new(1.0, 0.0), true);
  for _ in 0..20 * TPS {
    world.simulate(DT);
  }
  let drones =
    |world: &World| world.bullets().filter(|b| b.owner_id == PLAYER && !b.is_dead() && b.bbox.sides == Some(3)).count();
  assert!(drones(&world) > 0);

  morph(&mut world, Basic::MODEL.mid);
  world.simulate(DT);
  world.simulate(DT);
  assert_eq!(drones(&world), 0);
}

#[test]
fn arena_closer_turns_crashers_into_drones() {
  let mut world = World::new(&CRASHER_PEN);
  join(&mut world, PLAYER);
  morph(&mut world, ArenaCloser::MODEL.mid);
  input(&mut world, Vec2::new(1.0, 0.0), Vec2::ZERO, false);
  world.simulate(DT);
  input(&mut world, Vec2::ZERO, Vec2::ZERO, false);

  let bounds = *world.bounds();
  let mut seen = Visible::default();
  for _ in 0..20 * TPS {
    world.fill_shapes();
    world.query(bounds, &mut seen);
    world.clear_vanished();
    world.simulate(DT);
    if world.bullets().any(|b| b.owner_id == PLAYER && b.claimed()) {
      let killed = world
        .events()
        .iter()
        .any(|e| matches!(e, SimEvent::Kill { killer, .. } if *killer == GridEntity::Tank(PLAYER)));
      assert!(!killed, "conversion counted as a kill");
      assert!(
        seen.shapes.iter().any(|&id| world.vanished(GridEntity::Shape(id))),
        "converted crasher was not reported as vanished"
      );
      return;
    }
  }
  panic!("no crasher was converted");
}
