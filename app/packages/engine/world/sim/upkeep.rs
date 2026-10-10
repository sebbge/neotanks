use super::{Effect, GridEntity, Sim, SimEvent, Step};
use crate::entity::Physics;
use crate::world::Entities;

impl Sim {
  pub(super) fn apply_effects(&mut self, ids: &crate::Ids, entities: &mut Entities) {
    if self.effects.is_empty() {
      return;
    }
    let mut alloc = ids.lock().unwrap();
    for effect in self.effects.drain() {
      match effect {
        Effect::Convert { owner, shape: s_id, into } => {
          let (Some(tank), Some(shape)) = (entities.tanks.get_mut(&owner), entities.shapes.get(&s_id)) else {
            continue;
          };
          if shape.is_dead() || tank.claimed >= into.max {
            continue;
          }
          let mut bullet = into.create(shape, tank, alloc.alloc());
          bullet.base.serial = alloc.next_serial();
          tank.claimed += 1;
          entities.bullets.insert(bullet.id, bullet);
          entities.shapes.remove(&s_id);
          alloc.free(s_id);
          let key = GridEntity::Shape(s_id);
          self.vanished.insert(key);
          self.events.push(SimEvent::Vanish(key));
        }
      }
    }
  }

  pub(super) fn guard_bases(&mut self, σ: &Step, entities: &mut Entities) {
    if σ.bases.is_empty() {
      return;
    }
    let damage = σ.rules.base_damage * σ.dt;
    let mut fallen = Vec::new();
    for tank in entities.tanks.values_mut() {
      let Some(base) = σ.bases.iter().find(|b| b.guards_against(tank.team) && b.area.contains(tank.pos)) else {
        continue;
      };
      let push = base.outward(σ.bounds) * σ.per_s(σ.rules.base_push * tank.absorb);
      tank.vel += push;
      tank.hit(damage);
      if tank.is_dead() {
        fallen.push((tank.id, GridEntity::Base(base.team)));
      }
    }
    for (id, killer) in fallen {
      let Some(victim) = entities.tanks.remove(&id) else { continue };
      self.events.push(SimEvent::kill(GridEntity::Tank(id), killer));
      self.deaths.insert(id, (victim, killer));
    }
    for bullet in entities.bullets.values_mut() {
      if σ.bases.iter().any(|b| b.guards_against(bullet.team) && b.area.contains(bullet.pos)) {
        bullet.health = 0.0;
      }
    }
  }

  pub(super) fn count_alive_bullets(entities: &mut Entities) {
    for tank in entities.tanks.values_mut() {
      tank.reset_alive_bullets();
    }
    for bullet in entities.bullets.values_mut() {
      let Some(slot) = bullet.slot else { continue };
      match entities.tanks.get_mut(&bullet.owner_id) {
        Some(tank) if tank.mid == bullet.owner_mid => tank.count_alive_bullet(slot),
        Some(_) => bullet.health = 0.0,
        None => {}
      }
    }
  }
}
