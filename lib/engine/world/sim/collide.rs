use super::{Deaths, Effects, GridEntity, Sim, SimEvent};
use crate::entity::{CollideWith, Physics, bullet::Toucher};
use crate::types::{Allegiance, Team};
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

  fn fall(&mut self, id: u32, killer: GridEntity, killer_team: Option<Team>) -> bool {
    Sim::fall(self.entities, self.deaths, self.events, id, killer, killer_team)
  }

  fn reward(&mut self, killer: u32, victim_xp: u32) {
    if let Some(tank) = self.entities.tanks.get_mut(&killer) {
      tank.gain_xp(self.rules.kill_xp(victim_xp, tank.level), self.rules);
      tank.kills += 1;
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
    if !bullet.touching(shape) || !bullet.touch(Toucher { tank: None, team: None }, self.fx).settle(bullet, shape) {
      return;
    }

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
    if !tank.touch(shape, self.fx).settle(tank, shape) {
      return;
    }

    let Some((tank_died, shape_died)) = tank.collide(shape) else {
      return;
    };

    if shape_died {
      self.events.push(SimEvent::kill(GridEntity::Shape(s_id), GridEntity::Tank(t_id)));
      tank.gain_xp(self.rules.shape_xp(shape.xp), self.rules);
    }
    if tank_died {
      self.fall(t_id, GridEntity::Shape(s_id), None);
    }
  }

  fn bullet_tank(&mut self, b_id: u32, t_id: u32) {
    let Some(owner) = self.armed(b_id) else {
      return;
    };
    let (Some(bullet), Some(tank)) = (self.entities.bullets.get_mut(&b_id), self.entities.tanks.get_mut(&t_id)) else {
      return;
    };
    if !bullet.touching(tank) {
      return;
    }
    if !bullet.touch(Toucher { tank: Some(t_id), team: tank.team }, self.fx).settle(bullet, tank) {
      return;
    }
    if owner == t_id || bullet.team.allied(tank.team) {
      return;
    }

    let Some((_, tank_died)) = bullet.collide_scaled(tank, self.rules.bullet_tank_damage) else {
      return;
    };
    tank.mark_hit(Some(bullet.owner_id));

    if tank_died {
      let (owner, team, victim_xp) = (bullet.owner_id, bullet.team, tank.xp);
      if self.fall(t_id, GridEntity::Tank(owner), team) {
        self.reward(owner, victim_xp);
      }
    }
  }

  fn tank_tank(&mut self, id1: u32, id2: u32) {
    let [Some(t1), Some(t2)] = self.entities.tanks.get_disjoint_mut([&id1, &id2]) else {
      return;
    };
    if t1.traits.rigid && t2.traits.rigid {
      t1.brace(t2);
      return;
    }
    if t1.team.allied(t2.team) {
      t1.separate(t2);
      return;
    }

    let Some((t1_died, t2_died)) = t1.collide(t2) else {
      return;
    };
    t1.mark_hit(Some(id2));
    t2.mark_hit(Some(id1));

    let (xp1, xp2, team1, team2) = (t1.xp, t2.xp, t1.team, t2.team);
    let fell1 = t1_died && self.fall(id1, GridEntity::Tank(id2), team2);
    let fell2 = t2_died && self.fall(id2, GridEntity::Tank(id1), team1);
    if fell1 && !t2_died {
      self.reward(id2, xp1);
    }
    if fell2 && !t1_died {
      self.reward(id1, xp2);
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
    if !b1.touching(b2) {
      return;
    }
    let c1 = b1.touch(Toucher { tank: Some(o2), team: b2.team }, self.fx);
    let c2 = b2.touch(Toucher { tank: Some(o1), team: b1.team }, self.fx);
    if !c1.max(c2).settle(b1, b2) {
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
