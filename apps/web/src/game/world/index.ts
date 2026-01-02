import type {MapN, Vec2} from '@/types';
import {Tank, Bullet, Shape, XPBar} from '@/game/entity';
import type {Death} from '@/protocol/input';
import type {Input} from '@/protocol/output';

import type {RenderDefs} from '@/protocol';
import type {Delta, WorldState} from '@/protocol/input/types';

import {Engine} from '@/engine';

export interface Rect {
  min: Vec2;
  max: Vec2;
}
export class World {
  public engine: Engine; //TODO: privatize
  private xpBar: XPBar;

  public tanks: MapN<Tank> = new Map(); //TODO: privatize
  private bullets: MapN<Bullet> = new Map();
  private shapes: MapN<Shape> = new Map();

  public localPlayerId: number | null = null;

  private shapeHitTimers: MapN<number> = new Map();
  private tankHealTimers: MapN<number> = new Map();

  public bounds!: Rect;

  constructor(canvas: HTMLCanvasElement, defs: RenderDefs) {
    this.engine = new Engine(canvas, defs);
    this.xpBar = new XPBar(0);
  }

  public setDefs(defs: RenderDefs) {
    this.engine.defs = defs;
  }

  public updateLocals(
    dt: number,
    keys: Set<String>,
    mousePos: Vec2,
    shooting: boolean,
    death: Death | null
  ): Input | null {
    for (const [id, timer] of this.tankHealTimers) {
      const nt = timer - dt;
      if (nt <= 0) this.tankHealTimers.delete(id);
      else this.tankHealTimers.set(id, nt);
    }

    this.engine.updateDeathEffects(dt);

    for (const [id, timer] of this.shapeHitTimers) {
      const newTimer = timer - dt;
      if (newTimer <= 0) this.shapeHitTimers.delete(id);
      else this.shapeHitTimers.set(id, newTimer);
    }

    const localTank = this.tanks.get(this.localPlayerId ?? -1);
    if (localTank) {
      this.engine.canvas.camera.follow(localTank.pos, localTank.fov);

      let moveX = 0;
      let moveY = 0;
      if (keys.has('KeyW') || keys.has('ArrowUp')) moveY -= 1;
      if (keys.has('KeyS') || keys.has('ArrowDown')) moveY += 1;
      if (keys.has('KeyA') || keys.has('ArrowLeft')) moveX -= 1;
      if (keys.has('KeyD') || keys.has('ArrowRight')) moveX += 1;

      const worldPos = this.engine.canvas.camera.screenToWorld(mousePos.x, mousePos.y);
      const targetAngle = Math.atan2(worldPos.y - localTank.pos.y, worldPos.x - localTank.pos.x);

      localTank.tAngle = targetAngle;

      return {
        x: moveX,
        y: moveY,
        angle: targetAngle,
        shooting,
      };
    } else if (death) {
      const killerTank = this.tanks.get(death.killerId);
      if (killerTank) {
        this.engine.canvas.camera.follow(killerTank.pos, killerTank.fov);
      } else {
        const killerShape = this.shapes.get(death.killerId);
        if (killerShape) this.engine.canvas.camera.follow(killerShape.pos, 1);
        else this.engine.canvas.camera.follow({x: 0, y: 0}, 1);
      }
    }

    return null;
  }

  // FULL SNAPSHOT
  public applySnapshot(data: WorldState): void {
    // tanks
    const tankReceivedIds = new Set<number>();
    for (const fresh of data.tanks) {
      tankReceivedIds.add(fresh.id);

      const existing = this.tanks.get(fresh.id);
      if (existing) {
        if (fresh.health > existing.health) {
          if (!this.tankHealTimers.has(fresh.id)) this.tankHealTimers.set(fresh.id, 1);
        } else this.tankHealTimers.delete(fresh.id);
        existing.update(fresh);
      } else this.tanks.set(fresh.id, fresh);
    }

    for (const id of this.tanks.keys()) {
      if (!tankReceivedIds.has(id)) {
        const tank = this.tanks.get(id)!;
        this.engine.createDeathEffect(tank.pos, tank.radius, tank.color, 'tank', tank.sides, tank.angle);
        this.tankHealTimers.delete(id);
        this.tanks.delete(id);
      }
    }

    // bullets
    const bulletReceivedIds = new Set<number>();
    for (const fresh of data.bullets) {
      bulletReceivedIds.add(fresh.id);

      const existing = this.bullets.get(fresh.id);
      if (existing) existing.update(fresh);
      else this.bullets.set(fresh.id, fresh);
    }

    for (const id of this.bullets.keys()) {
      if (!bulletReceivedIds.has(id)) {
        const bullet = this.bullets.get(id)!;
        this.engine.createDeathEffect(bullet.pos, bullet.radius, bullet.color, 'bullet', bullet.sides, bullet.angle);
        this.bullets.delete(id);
      }
    }

    // shapes
    const shapeReceivedIds = new Set<number>();
    for (const fresh of data.shapes) {
      shapeReceivedIds.add(fresh.id);

      const existing = this.shapes.get(fresh.id);
      if (existing) {
        if (fresh.health < existing.health) this.shapeHitTimers.set(fresh.id, 0.2);
        existing.update(fresh);
      } else this.shapes.set(fresh.id, fresh);
    }

    for (const id of this.shapes.keys()) {
      if (!shapeReceivedIds.has(id)) {
        const shape = this.shapes.get(id)!;
        this.engine.createDeathEffect(shape.pos, shape.radius, shape.color, 'shape', shape.sides, shape.angle);
        this.shapeHitTimers.delete(id);
        this.shapes.delete(id);
      }
    }
  }

  public applyDelta(data: Delta): void {
    console.log(`DELTA: T:${data.tanksUpdated.length} S:${data.shapesUpdated.length}`);

    // tanks
    for (const u of data.tanksUpdated) {
      const existing = this.tanks.get(u.id);
      if (existing) {
        if (u.fields.health !== undefined) {
          if (u.fields.health > existing.health && !this.tankHealTimers.has(u.id)) this.tankHealTimers.set(u.id, 1);
          else this.tankHealTimers.delete(u.id);
        }

        existing.partialUpdate(u.fields);
      } else if (u.fields instanceof Tank) this.tanks.set(u.id, u.fields);
    }

    for (const id of data.tanksRemoved) {
      const tank = this.tanks.get(id);
      if (tank) {
        this.engine.createDeathEffect(tank.pos, tank.radius, tank.color, 'tank', tank.sides, tank.angle);
        this.tankHealTimers.delete(id);
        this.tanks.delete(id);
      }
    }

    // bullets
    for (const u of data.bulletsUpdated) {
      const existing = this.bullets.get(u.id);
      if (existing) existing.partialUpdate(u.fields);
      else if (u.fields instanceof Bullet) this.bullets.set(u.id, u.fields);
    }

    for (const id of data.bulletsRemoved) {
      const bullet = this.bullets.get(id);
      if (bullet) {
        this.engine.createDeathEffect(bullet.pos, bullet.radius, bullet.color, 'bullet', bullet.sides, bullet.angle);
        this.bullets.delete(id);
      }
    }

    // shapes
    for (const u of data.shapesUpdated) {
      const existing = this.shapes.get(u.id);
      if (existing) {
        if (u.fields.health !== undefined && u.fields.health < existing.health) this.shapeHitTimers.set(u.id, 0.2);
        existing.partialUpdate(u.fields);
      } else if (u.fields instanceof Shape) this.shapes.set(u.id, u.fields);
    }

    for (const id of data.shapesRemoved) {
      const shape = this.shapes.get(id);
      if (shape) {
        this.engine.createDeathEffect(shape.pos, shape.radius, shape.color, 'shape', shape.sides, shape.angle);
        this.shapeHitTimers.delete(id);
        this.shapes.delete(id);
      }
    }
  }

  public render(
    dt: number,
    canvas: HTMLCanvasElement,
    ctx: CanvasRenderingContext2D,
    latency: string,
    death: Death | null
  ): void {
    ctx.fillStyle = '#CDCDCD';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    const localTank = this.tanks.get(this.localPlayerId ?? -1);

    this.engine.grid();
    this.engine.worldBounds(this.bounds);
    this.engine.shapes(dt, this.shapes, this.shapeHitTimers);
    this.engine.bullets(dt, this.bullets);
    this.engine.tanks(dt, this.tanks);
    this.engine.deathEffects();

    if (localTank) {
      this.xpBar.render(dt, this.engine.canvas, localTank);
      if (localTank.statPoints > 0) this.engine.renderStatPanel(localTank);
    }

    if (death) {
      let killer = this.tanks.get(death.killerId);
      this.engine.deathScreen(death, killer);
      return;
    }

    this.engine.ui(latency, this.tanks, this.localPlayerId);
  }
}
