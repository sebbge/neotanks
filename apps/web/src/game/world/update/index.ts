import type {Delta, WorldState, Death} from '@/controller/protocol/input';
import type {Input} from '@/controller/protocol/output';
import type {Inputs} from '@/game/inputs';
import type {Camera} from '../render';

import {Tank, Bullet, Shape, type Entities} from '@/game/world/entity';
export class Updater {
  public updateLocals(
    entities: Entities,
    camera: Camera,
    inputs: Inputs,
    death: Death | null,
    playerId: number,
    dt: number
  ): Input | null {
    for (const [id, timer] of entities.tankHealTimers) {
      const nt = timer - dt;
      if (nt <= 0) entities.tankHealTimers.delete(id);
      else entities.tankHealTimers.set(id, nt);
    }

    // death fx
    for (let i = entities.deathFX.length - 1; i >= 0; i--) {
      const effect = entities.deathFX[i]!;
      effect.lifetime += dt;

      const progress = effect.lifetime / effect.maxLifetime;
      effect.alpha = 1 - progress;
      effect.scale = 1 + progress * 0.5;

      if (effect.lifetime >= effect.maxLifetime) entities.deathFX.splice(i, 1);
    }

    for (const [id, timer] of entities.shapeHitTimers) {
      const newTimer = timer - dt;
      if (newTimer <= 0) entities.shapeHitTimers.delete(id);
      else entities.shapeHitTimers.set(id, newTimer);
    }

    const localTank = entities.tanks.get(playerId);
    if (localTank) {
      camera.follow(localTank.pos, localTank.fov);

      let moveX = 0;
      let moveY = 0;
      if (inputs.keys.has('KeyW') || inputs.keys.has('ArrowUp')) moveY -= 1;
      if (inputs.keys.has('KeyS') || inputs.keys.has('ArrowDown')) moveY += 1;
      if (inputs.keys.has('KeyA') || inputs.keys.has('ArrowLeft')) moveX -= 1;
      if (inputs.keys.has('KeyD') || inputs.keys.has('ArrowRight')) moveX += 1;

      const worldPos = camera.screenToWorld(inputs.mousePos.x, inputs.mousePos.y);
      const targetAngle = Math.atan2(worldPos.y - localTank.pos.y, worldPos.x - localTank.pos.x);

      localTank.tAngle = targetAngle;

      return {
        x: moveX,
        y: moveY,
        angle: targetAngle,
        shooting: inputs.leftClick,
      };
    } else if (death) {
      const killerTank = entities.tanks.get(death.killerId);
      if (killerTank) {
        camera.follow(killerTank.pos, killerTank.fov);
      } else {
        const killerShape = entities.shapes.get(death.killerId);
        if (killerShape) camera.follow(killerShape.pos, 1);
        else camera.follow({x: 0, y: 0}, 1);
      }
    }

    return null;
  }

  public applySnapshot(entities: Entities, data: WorldState): void {
    // tanks
    const tankReceivedIds = new Set<number>();
    for (const fresh of data.tanks) {
      tankReceivedIds.add(fresh.id);

      const existing = entities.tanks.get(fresh.id);
      if (existing) {
        if (fresh.health > existing.health) {
          if (!entities.tankHealTimers.has(fresh.id)) entities.tankHealTimers.set(fresh.id, 1);
        } else entities.tankHealTimers.delete(fresh.id);
        existing.update(fresh);
      } else entities.tanks.set(fresh.id, fresh);
    }

    for (const id of entities.tanks.keys()) {
      if (!tankReceivedIds.has(id)) {
        const tank = entities.tanks.get(id)!;
        entities.deathFX.push({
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
        entities.tankHealTimers.delete(id);
        entities.tanks.delete(id);
      }
    }

    // bullets
    const bulletReceivedIds = new Set<number>();
    for (const fresh of data.bullets) {
      bulletReceivedIds.add(fresh.id);

      const existing = entities.bullets.get(fresh.id);
      if (existing) existing.update(fresh);
      else entities.bullets.set(fresh.id, fresh);
    }

    for (const id of entities.bullets.keys()) {
      if (!bulletReceivedIds.has(id)) {
        const bullet = entities.bullets.get(id)!;
        entities.deathFX.push({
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
        entities.bullets.delete(id);
      }
    }

    // shapes
    const shapeReceivedIds = new Set<number>();
    for (const fresh of data.shapes) {
      shapeReceivedIds.add(fresh.id);

      const existing = entities.shapes.get(fresh.id);
      if (existing) {
        if (fresh.health < existing.health) entities.shapeHitTimers.set(fresh.id, 0.2);
        existing.update(fresh);
      } else entities.shapes.set(fresh.id, fresh);
    }

    for (const id of entities.shapes.keys()) {
      if (!shapeReceivedIds.has(id)) {
        const shape = entities.shapes.get(id)!;
        entities.deathFX.push({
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
        entities.shapeHitTimers.delete(id);
        entities.shapes.delete(id);
      }
    }
  }

  public applyDelta(entities: Entities, data: Delta): void {
    console.log(`DELTA: T:${data.tanksUpdated.length} S:${data.shapesUpdated.length}`);

    // tanks
    for (const u of data.tanksUpdated) {
      const existing = entities.tanks.get(u.id);
      if (existing) {
        if (u.fields.health !== undefined) {
          if (u.fields.health > existing.health && !entities.tankHealTimers.has(u.id))
            entities.tankHealTimers.set(u.id, 1);
          else entities.tankHealTimers.delete(u.id);
        }

        existing.partialUpdate(u.fields);
      } else if (u.fields instanceof Tank) entities.tanks.set(u.id, u.fields);
    }

    for (const id of data.tanksRemoved) {
      const tank = entities.tanks.get(id);
      if (tank) {
        entities.deathFX.push({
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
        entities.tankHealTimers.delete(id);
        entities.tanks.delete(id);
      }
    }

    // bullets
    for (const u of data.bulletsUpdated) {
      const existing = entities.bullets.get(u.id);
      if (existing) existing.partialUpdate(u.fields);
      else if (u.fields instanceof Bullet) entities.bullets.set(u.id, u.fields);
    }

    for (const id of data.bulletsRemoved) {
      const bullet = entities.bullets.get(id);
      if (bullet) {
        console.log('2: ', bullet.angle);
        entities.deathFX.push({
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
        entities.bullets.delete(id);
      }
    }

    // shapes
    for (const u of data.shapesUpdated) {
      const existing = entities.shapes.get(u.id);
      if (existing) {
        if (u.fields.health !== undefined && u.fields.health < existing.health) entities.shapeHitTimers.set(u.id, 0.2);
        existing.partialUpdate(u.fields);
      } else if (u.fields instanceof Shape) entities.shapes.set(u.id, u.fields);
    }

    for (const id of data.shapesRemoved) {
      const shape = entities.shapes.get(id);
      if (shape) {
        entities.deathFX.push({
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
        entities.shapeHitTimers.delete(id);
        entities.shapes.delete(id);
      }
    }
  }
}
