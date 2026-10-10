use super::{Deaths, Effects, GridEntity, Sim, SimEvent};
use crate::entity::{CollideWith, tank::module::Contact};
use crate::types::Allegiance;
use crate::world::{Entities, rules::WorldRules};

struct Collisions<'a> {
  rules: &'a WorldRules,
  entities: &'a mut Entities,
  deaths: &'a mut Deaths,
  events: &'a mut Vec<SimEvent>,
  fx: &'a mut Effects,
}

impl Sim {
  pub(super) fn collide(&mut self, rules: &WorldRules, entities: &mut Entities) {
    let mut pass =
      Collisions { rules, entities, deaths: &mut self.deaths, events: &mut self.events, fx: &mut self.effects };
    self.grid.for_each_pair(|e1, e2| pass.pair(e1, e2));
  }
}

impl Collisions<'_> {
  fn pair(&mut self, e1: GridEntity, e2: GridEntity) {
    let (p1, p2) = if e1 < e2 { (e1, e2) } else { (e2, e1) };
    match (p1, p2) {
      (GridEntity::Bullet(b), GridEntity::Shape(s)) => self.bullet_shape(b, s),
      (GridEntity::Tank(t), GridEntity::Shape(s)) => self.tank_shape(t, s),
      (GridEntity::Bullet(b), GridEntity::Tank(t)) => self.bullet_tank(b, t),

      (GridEntity::Tank(t1), GridEntity::Tank(t2)) => self.tank_tank(t1, t2),
      (GridEntity::Bullet(b1), GridEntity::Bullet(b2)) => self.bullet_bullet(b1, b2),
      (GridEntity::Shape(s1), GridEntity::Shape(s2)) => self.shape_shape(s1, s2),
      _ => {}
    }
  }

  fn armed(&self, b_id: u32) -> Option<u32> {
    let owner = self.entities.bullets.get(&b_id)?.owner_id;
    (self.rules.posthumous_bullets || self.entities.tanks.contains_key(&owner)).then_some(owner)
  }

  fn bullet_shape(&mut self, b_id: u32, s_id: u32) {
    if self.armed(b_id).is_none() {
      return;
    }
    let (Some(bullet), Some(shape)) = (self.entities.bullets.get_mut(&b_id), self.entities.shapes.get_mut(&s_id))
    else {
      return;
    };

    let Some((_, shape_died)) = bullet.collide(shape) else {
      return;
    };

    if shape_died {
      self.events.push(SimEvent::kill(GridEntity::Shape(s_id), GridEntity::Tank(bullet.owner_id)));
      if let Some(tank) = self.entities.tanks.get_mut(&bullet.owner_id) {
        tank.gain_xp(self.rules.shape_xp(shape.xp), self.rules);
      }
    }
  }

  fn tank_shape(&mut self, t_id: u32, s_id: u32) {
    let (Some(tank), Some(shape)) = (self.entities.tanks.get_mut(&t_id), self.entities.shapes.get_mut(&s_id)) else {
      return;
    };
    if !tank.touching(shape) {
      return;
    }
    if tank.touch(shape, self.fx) == Contact::Push {
      tank.separate(shape);
      return;
    }

    let Some((tank_died, shape_died)) = tank.collide(shape) else {
      return;
    };

    if shape_died {
      self.events.push(SimEvent::kill(GridEntity::Shape(s_id), GridEntity::Tank(t_id)));
      tank.gain_xp(self.rules.shape_xp(shape.xp), self.rules);
    }
    if tank_died && let Some(victim) = self.entities.tanks.remove(&t_id) {
      self.events.push(SimEvent::kill(GridEntity::Tank(t_id), GridEntity::Shape(s_id)));
      self.deaths.insert(t_id, (victim, GridEntity::Shape(s_id)));
    }
  }

  fn bullet_tank(&mut self, b_id: u32, t_id: u32) {
    if self.armed(b_id).is_none_or(|owner| owner == t_id) {
      return;
    }
    let (Some(bullet), Some(tank)) = (self.entities.bullets.get_mut(&b_id), self.entities.tanks.get_mut(&t_id)) else {
      return;
    };
    if bullet.team.allied(tank.team) {
      return;
    }

    let Some((_, tank_died)) = bullet.collide(tank) else {
      return;
    };
    tank.mark_hit(Some(bullet.owner_id));

    if tank_died {
      self.events.push(SimEvent::kill(GridEntity::Tank(t_id), GridEntity::Tank(bullet.owner_id)));
      let victim_xp = tank.xp;
      if let Some(killer) = self.entities.tanks.get_mut(&bullet.owner_id) {
        let reward = self.rules.kill_xp(victim_xp, killer.level);
        killer.gain_xp(reward, self.rules);
        killer.kills += 1;
      }

      if let Some(victim) = self.entities.tanks.remove(&t_id) {
        self.deaths.insert(t_id, (victim, GridEntity::Tank(bullet.owner_id)));
      }
    }
  }

  fn tank_tank(&mut self, id1: u32, id2: u32) {
    let [Some(t1), Some(t2)] = self.entities.tanks.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    if t1.team.allied(t2.team) {
      t1.separate(t2);
      return;
    }

    let Some((t1_died, t2_died)) = t1.collide(t2) else {
      return;
    };
    t1.mark_hit(Some(id2));
    t2.mark_hit(Some(id1));

    if t1_died && !t2_died {
      t2.kills += 1;
      t2.gain_xp(self.rules.kill_xp(t1.xp, t2.level), self.rules);
    }
    if t2_died && !t1_died {
      t1.kills += 1;
      t1.gain_xp(self.rules.kill_xp(t2.xp, t1.level), self.rules);
    }

    if t1_died && let Some(victim) = self.entities.tanks.remove(&id1) {
      self.events.push(SimEvent::kill(GridEntity::Tank(id1), GridEntity::Tank(id2)));
      self.deaths.insert(id1, (victim, GridEntity::Tank(id2)));
    }
    if t2_died && let Some(victim) = self.entities.tanks.remove(&id2) {
      self.events.push(SimEvent::kill(GridEntity::Tank(id2), GridEntity::Tank(id1)));
      self.deaths.insert(id2, (victim, GridEntity::Tank(id1)));
    }
  }

  fn bullet_bullet(&mut self, id1: u32, id2: u32) {
    let (Some(o1), Some(o2)) = (self.armed(id1), self.armed(id2)) else {
      return;
    };
    let [Some(b1), Some(b2)] = self.entities.bullets.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    if o1 == o2 && !self.rules.own_bullet_collision {
      if b1.slot.is_some() && b2.slot.is_some() {
        b1.separate(b2);
      }
      return;
    }
    if o1 != o2 && b1.team.allied(b2.team) {
      return;
    }

    b1.collide(b2);
  }

  fn shape_shape(&mut self, id1: u32, id2: u32) {
    let [Some(s1), Some(s2)] = self.entities.shapes.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    s1.collide(s2);
  }
}
