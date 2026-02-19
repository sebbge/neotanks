import type {Protocol} from '@/controller/Protocol';

import {type Entities, Tank, Bullet, Shape} from '@/world/entity';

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

    for (const [id, timer] of this.entities.tankHitTimers) {
      const nt = timer - dt;
      if (nt <= 0) this.entities.tankHitTimers.delete(id);
      else this.entities.tankHitTimers.set(id, nt);
    }

    for (const [id, effect] of this.entities.deathFX) {
      effect.lifetime += dt;

      effect.pos.x += effect.vel.x * dt;
      effect.pos.y += effect.vel.y * dt;
      effect.vel.x *= Math.pow(0.1, dt);
      effect.vel.y *= Math.pow(0.1, dt);

      const progress = effect.lifetime / effect.maxLifetime;
      effect.alpha = 1 - progress;
      effect.scale = 1 + progress * 0.5;

      if (effect.lifetime >= effect.maxLifetime) this.entities.deathFX.delete(id);
    }

    for (const [id, timer] of this.entities.shapeHitTimers) {
      const newTimer = timer - dt;
      if (newTimer <= 0) this.entities.shapeHitTimers.delete(id);
      else this.entities.shapeHitTimers.set(id, newTimer);
    }

    for (const [id, tank] of this.entities.tanks) {
      if (tank.dying) {
        if (Math.abs(tank.healthBar.getValue()) < 1) {
          this.entities.deathFX.set(tank.id, {
            pos: tank.pos,
            vel: tank.getVel(),
            radius: tank.radius,
            color: tank.color,
            type: 'tank',
            sides: tank.sides,
            angle: tank.angle,
            alpha: 1,
            scale: 1,
            lifetime: 0,
            maxLifetime: 0.4,
          });

          this.entities.tankHealTimers.delete(id);
          this.entities.tankHitTimers.delete(id);
          this.entities.tanks.delete(id);
        }
      }
    }

    for (const [id, shape] of this.entities.shapes) {
      if (shape.dying) {
        if (Math.abs(shape.healthBar.getValue()) < 1) {
          this.entities.deathFX.set(shape.id, {
            pos: shape.pos,
            vel: shape.getVel(),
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

  public applyDelta(data: Protocol.Packet.Input.Delta): void {
    // console.log(`DELTA: T:${data.tanksUpdated.length} S:${data.shapesUpdated.length}`);

    // tanks
    for (const u of data.tanksUpdated) {
      const existing = this.entities.tanks.get(u.id);
      if (existing) {
        if (u.fields.health !== undefined) {
          if (u.fields.health > existing.health && !this.entities.tankHealTimers.has(u.id)) {
            this.entities.tankHealTimers.set(u.id, 1);
          } else {
            this.entities.tankHealTimers.delete(u.id);

            if (u.fields.health < existing.health) {
              this.entities.tankHitTimers.set(u.id, 0.2);
            }
          }
        }

        existing.partialUpdate(u.fields);
      } else if (u.fields instanceof Tank) this.entities.tanks.set(u.id, u.fields);
    }

    for (const id of data.tanksRemoved) {
      const tank = this.entities.tanks.get(id);
      if (tank && !tank.dying) {
        tank.dying = true;
        tank.health = 0;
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
        if (!this.entities.deathFX.has(bullet.id)) {
          const vel = bullet.getVel();
          this.entities.deathFX.set(bullet.id, {
            pos: bullet.pos,
            vel,
            radius: bullet.radius,
            color: bullet.color,
            type: 'bullet',
            sides: bullet.sides,
            angle: Math.atan2(vel.y, vel.x),
            alpha: 1,
            scale: 1,
            lifetime: 0,
            maxLifetime: 0.15,
          });
        }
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
      if (shape && !shape.dying) {
        shape.dying = true;
        shape.health = 0;
      }
    }
  }
}
