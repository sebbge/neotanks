import type {Delta, WorldState, Death} from '@/controller/protocol/input';
import type {Input} from '@/controller/protocol/output';

import type {Inputs} from '@/game/inputs';
import type {Canvas} from '@/game/world/render';

import {Tank, Bullet, Shape, type Entities} from '@/game/world/entity';
export class Updater {
  private entities: Entities;

  constructor(entities: Entities) {
    this.entities = entities;
  }

  public locals(dt: number) {
    for (const [id, timer] of this.entities.tankHealTimers) {
      const nt = timer - dt;
      if (nt <= 0) this.entities.tankHealTimers.delete(id);
      else this.entities.tankHealTimers.set(id, nt);
    }

    // death fx
    for (let i = this.entities.deathFX.length - 1; i >= 0; i--) {
      const effect = this.entities.deathFX[i]!;
      effect.lifetime += dt;

      const progress = effect.lifetime / effect.maxLifetime;
      effect.alpha = 1 - progress;
      effect.scale = 1 + progress * 0.5;

      if (effect.lifetime >= effect.maxLifetime) this.entities.deathFX.splice(i, 1);
    }

    for (const [id, timer] of this.entities.shapeHitTimers) {
      const newTimer = timer - dt;
      if (newTimer <= 0) this.entities.shapeHitTimers.delete(id);
      else this.entities.shapeHitTimers.set(id, newTimer);
    }
  }

  public applySnapshot(data: WorldState): void {
    // tanks
    const tankReceivedIds = new Set<number>();
    for (const fresh of data.tanks) {
      tankReceivedIds.add(fresh.id);

      const existing = this.entities.tanks.get(fresh.id);
      if (existing) {
        if (fresh.health > existing.health) {
          if (!this.entities.tankHealTimers.has(fresh.id)) this.entities.tankHealTimers.set(fresh.id, 1);
        } else this.entities.tankHealTimers.delete(fresh.id);
        existing.update(fresh);
      } else this.entities.tanks.set(fresh.id, fresh);
    }

    for (const id of this.entities.tanks.keys()) {
      if (!tankReceivedIds.has(id)) {
        const tank = this.entities.tanks.get(id)!;
        this.entities.deathFX.push({
          pos: tank.pos,
          radius: tank.radius,
          color: tank.color,
          type: 'tank',
          sides: tank.sides,
          angle: tank.angle,
          alpha: 1,
          scale: 1,
          lifetime: 0,
          maxLifetime: 0.3,
        });
        this.entities.tankHealTimers.delete(id);
        this.entities.tanks.delete(id);
      }
    }

    // bullets
    const bulletReceivedIds = new Set<number>();
    for (const fresh of data.bullets) {
      bulletReceivedIds.add(fresh.id);

      const existing = this.entities.bullets.get(fresh.id);
      if (existing) existing.update(fresh);
      else this.entities.bullets.set(fresh.id, fresh);
    }

    for (const id of this.entities.bullets.keys()) {
      if (!bulletReceivedIds.has(id)) {
        const bullet = this.entities.bullets.get(id)!;
        this.entities.deathFX.push({
          pos: bullet.pos,
          radius: bullet.radius,
          color: bullet.color,
          type: 'bullet',
          sides: bullet.sides,
          angle: bullet.angle,
          alpha: 1,
          scale: 1,
          lifetime: 0,
          maxLifetime: 0.15,
        });
        this.entities.bullets.delete(id);
      }
    }

    // shapes
    const shapeReceivedIds = new Set<number>();
    for (const fresh of data.shapes) {
      shapeReceivedIds.add(fresh.id);

      const existing = this.entities.shapes.get(fresh.id);
      if (existing) {
        if (fresh.health < existing.health) this.entities.shapeHitTimers.set(fresh.id, 0.2);
        existing.update(fresh);
      } else this.entities.shapes.set(fresh.id, fresh);
    }

    for (const id of this.entities.shapes.keys()) {
      if (!shapeReceivedIds.has(id)) {
        const shape = this.entities.shapes.get(id)!;
        this.entities.deathFX.push({
          pos: shape.pos,
          radius: shape.radius,
          color: shape.color,
          type: 'shape',
          sides: shape.sides,
          angle: shape.angle,
          alpha: 1,
          scale: 1,
          lifetime: 0,
          maxLifetime: 0.3,
        });
        this.entities.shapeHitTimers.delete(id);
        this.entities.shapes.delete(id);
      }
    }
  }

  public applyDelta(data: Delta): void {
    console.log(`DELTA: T:${data.tanksUpdated.length} S:${data.shapesUpdated.length}`);

    // tanks
    for (const u of data.tanksUpdated) {
      const existing = this.entities.tanks.get(u.id);
      if (existing) {
        if (u.fields.health !== undefined) {
          if (u.fields.health > existing.health && !this.entities.tankHealTimers.has(u.id))
            this.entities.tankHealTimers.set(u.id, 1);
          else this.entities.tankHealTimers.delete(u.id);
        }

        existing.partialUpdate(u.fields);
      } else if (u.fields instanceof Tank) this.entities.tanks.set(u.id, u.fields);
    }

    for (const id of data.tanksRemoved) {
      const tank = this.entities.tanks.get(id);
      if (tank) {
        this.entities.deathFX.push({
          pos: tank.pos,
          radius: tank.radius,
          color: tank.color,
          type: 'tank',
          sides: tank.sides,
          angle: tank.angle,
          alpha: 1,
          scale: 1,
          lifetime: 0,
          maxLifetime: 0.3,
        });
        this.entities.tankHealTimers.delete(id);
        this.entities.tanks.delete(id);
      }
    }

    // bullets
    for (const u of data.bulletsUpdated) {
      const existing = this.entities.bullets.get(u.id);
      if (existing) existing.partialUpdate(u.fields);
      else if (u.fields instanceof Bullet) this.entities.bullets.set(u.id, u.fields);
    }

    for (const id of data.bulletsRemoved) {
      const bullet = this.entities.bullets.get(id);
      if (bullet) {
        console.log('2: ', bullet.angle);
        this.entities.deathFX.push({
          pos: bullet.pos,
          radius: bullet.radius,
          color: bullet.color,
          type: 'bullet',
          sides: bullet.sides,
          angle: bullet.angle,
          alpha: 1,
          scale: 1,
          lifetime: 0,
          maxLifetime: 0.15,
        });
        this.entities.bullets.delete(id);
      }
    }

    // shapes
    for (const u of data.shapesUpdated) {
      const existing = this.entities.shapes.get(u.id);
      if (existing) {
        if (u.fields.health !== undefined && u.fields.health < existing.health)
          this.entities.shapeHitTimers.set(u.id, 0.2);
        existing.partialUpdate(u.fields);
      } else if (u.fields instanceof Shape) this.entities.shapes.set(u.id, u.fields);
    }

    for (const id of data.shapesRemoved) {
      const shape = this.entities.shapes.get(id);
      if (shape) {
        this.entities.deathFX.push({
          pos: shape.pos,
          radius: shape.radius,
          color: shape.color,
          type: 'shape',
          sides: shape.sides,
          angle: shape.angle,
          alpha: 1,
          scale: 1,
          lifetime: 0,
          maxLifetime: 0.3,
        });
        this.entities.shapeHitTimers.delete(id);
        this.entities.shapes.delete(id);
      }
    }
  }
}
