import type {MapN, Vec2} from '@/types';
import type {Tank, TankState, Bullet, BulletState, Shape, ShapeState, Death} from '@/game/models';
import type {Engine} from './Engine';
import type {InputPayload} from '@/connection';

export interface Rect {
  min: Vec2;
  max: Vec2;
}
export class World {
  public tanks: MapN<Tank> = new Map();
  private bullets: MapN<Bullet> = new Map();
  private shapes: MapN<Shape> = new Map();
  private shapeHitTimers: MapN<number> = new Map();
  private tankHealTimers: MapN<number> = new Map();
  public localPlayerId: number | null = null;

  public bounds: Rect = {min: {x: -1000, y: -1000}, max: {x: 1000, y: 1000}};

  private engine: Engine;

  constructor(engine: Engine) {
    this.engine = engine;
  }
  public updateLocals(
    dt: number,
    keys: Set<String>,
    mousePos: Vec2,
    shooting: boolean,
    death: Death | null
  ): InputPayload | null {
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

    // camera follows tank
    const localTank = this.tanks.get(this.localPlayerId || -1);
    if (localTank) {
      this.engine.camera.follow(localTank.pos, localTank.fov, true);

      let moveX = 0;
      let moveY = 0;
      if (keys.has('KeyW') || keys.has('ArrowUp')) moveY -= 1;
      if (keys.has('KeyS') || keys.has('ArrowDown')) moveY += 1;
      if (keys.has('KeyA') || keys.has('ArrowLeft')) moveX -= 1;
      if (keys.has('KeyD') || keys.has('ArrowRight')) moveX += 1;

      const worldPos = this.engine.camera.screenToWorld(mousePos.x, mousePos.y);
      const targetAngle = Math.atan2(worldPos.y - localTank.pos.y, worldPos.x - localTank.pos.x);

      return {
        moveX,
        moveY,
        targetAngle,
        shooting,
      };
    } else if (death) {
      const killer = this.tanks.get(death.killerId);
      if (killer) {
        console.log(death);
        if (killer) this.engine.camera.follow(killer.pos, killer.fov, true);
        else this.engine.camera.follow({x: 0, y: 0}, 1, true);
      }
    }

    return null;
  }

  public update(data: {tanks: TankState[]; bullets: BulletState[]; shapes: ShapeState[]}): void {
    //= Tanks
    const tankReceivedIds = new Set<number>();
    for (const state of data.tanks) {
      tankReceivedIds.add(state.id);

      const existing = this.tanks.get(state.id);
      if (existing) {
        existing.target = state.pos;
        existing.targetAngle = state.angle;

        existing.radius = state.radius;
        if (state.health > existing.health) {
          if (!this.tankHealTimers.has(state.id)) this.tankHealTimers.set(state.id, 1);
        } else this.tankHealTimers.delete(state.id);
        existing.health = state.health;
        existing.maxHealth = state.maxHealth;
        existing.level = state.level;
        existing.xp = state.xp;
        existing.statPoints = state.statPoints;
        existing.color = state.color;
        existing.sides = state.sides;
      } else {
        this.tanks.set(state.id, {
          ...state,

          target: state.pos,
          targetAngle: state.angle,
          barrelRecoil: 0,
        });
      }
    }

    // deaths
    for (const id of this.tanks.keys()) {
      if (!tankReceivedIds.has(id)) {
        const tank = this.tanks.get(id)!;
        this.engine.createDeathEffect(tank.pos, tank.radius, tank.color, 'tank', tank.sides, tank.angle);
        this.tankHealTimers.delete(id);
        this.tanks.delete(id);
      }
    }

    //= Bullets
    const bulletReceivedIds = new Set<number>();
    for (const state of data.bullets) {
      bulletReceivedIds.add(state.id);

      const existing = this.bullets.get(state.id);
      if (existing) {
        existing.targetPos = state.pos;

        existing.radius = state.radius;
        existing.color = state.color;
        existing.sides = state.sides;
        existing.angle = state.angle;
      } else {
        const tank = this.tanks.get(state.ownerId);
        if (tank) tank.barrelRecoil = 1.0;

        this.bullets.set(state.id, {
          ...state,
          targetPos: state.pos,
        });
      }
    }

    for (const id of this.bullets.keys()) {
      if (!bulletReceivedIds.has(id)) {
        const bullet = this.bullets.get(id)!;
        this.engine.createDeathEffect(bullet.pos, bullet.radius, bullet.color, 'bullet', bullet.sides, bullet.angle);
        this.bullets.delete(id);
      }
    }

    //= Shapes
    const shapeReceivedIds = new Set<number>();
    for (const state of data.shapes) {
      shapeReceivedIds.add(state.id);

      const existing = this.shapes.get(state.id);
      if (existing) {
        if (state.health < existing.health) this.shapeHitTimers.set(state.id, 0.2);

        existing.targetPos = state.pos;
        existing.targetAngle = state.angle;

        existing.sides = state.sides;
        existing.radius = state.radius;
        existing.color = state.color;
        existing.health = state.health;
        existing.maxHealth = state.maxHealth;
      } else {
        this.shapes.set(state.id, {
          ...state,
          targetPos: state.pos,
          targetAngle: state.angle,
        });
      }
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

  public render(
    dt: number,
    canvas: HTMLCanvasElement,
    ctx: CanvasRenderingContext2D,
    latency: number,
    death: Death | null
  ): void {
    ctx.fillStyle = '#CDCDCD';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    this.engine.grid();
    this.engine.worldBounds(this.bounds);
    this.engine.shapes(dt, this.shapes, this.shapeHitTimers);
    this.engine.bullets(dt, this.bullets);
    this.engine.tanks(dt, this.tanks, this.tankHealTimers, this.localPlayerId);
    this.engine.deathEffects();

    if (death) {
      let killer = this.tanks.get(death.killerId);
      this.engine.deathScreen(death, killer);
      return;
    }

    this.engine.ui(dt, latency, this.tanks, this.localPlayerId);
  }
}
