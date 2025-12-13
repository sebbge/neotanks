import type {MapN, Vec2} from '@/types';
import type {Tank, TankState, BulletState, ShapeState, DeathInfo} from '@/game/models';
import type {Engine} from './Engine';
import type {InputPayload} from '@/connection';

export class World {
  public tanks: MapN<Tank> = new Map();
  private bullets: MapN<BulletState> = new Map();
  private shapes: MapN<ShapeState> = new Map();
  private shapeHitTimers: MapN<number> = new Map();
  private tankHealTimers: MapN<number> = new Map();
  public localPlayerId: number | null = null;

  public size: number = 4000;

  private engine: Engine;

  constructor(engine: Engine) {
    this.engine = engine;
  }
  public updateLocals(dt: number, keys: Set<String>, mousePos: Vec2, shooting: boolean): InputPayload | null {
    // interpolate tanks
    for (const tank of this.tanks.values()) {
      tank.pos.x += (tank.target.x - tank.pos.x) * Math.min(1, dt * 15);
      tank.pos.y += (tank.target.y - tank.pos.y) * Math.min(1, dt * 15);

      // angle interpolation
      let angleDiff = tank.targetAngle - tank.angle;
      while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
      while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
      tank.angle += angleDiff * Math.min(1, dt * 15);

      // barrel recoil
      if (tank.barrelRecoil > 0) tank.barrelRecoil = Math.max(0, tank.barrelRecoil - dt * 2); // 0.2s
    }

    // heal timers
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
      this.engine.camera.follow(localTank.pos.x, localTank.pos.y, localTank.radius, false);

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
    }

    return null;
  }

  public update(data: {tanks: TankState[]; bullets: BulletState[]; shapes: ShapeState[]}): void {
    const receivedIds = new Set<number>();

    // tanks
    for (const state of data.tanks) {
      receivedIds.add(state.id);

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
      } else {
        this.tanks.set(state.id, {
          id: state.id,
          pos: state.pos,
          angle: state.angle,
          radius: state.radius,
          health: state.health,
          maxHealth: state.maxHealth,
          level: state.level,
          xp: state.xp,
          statPoints: state.statPoints,
          color: state.color,
          name: state.name,

          target: state.pos,
          targetAngle: state.angle,
          barrelRecoil: 0,
        });
      }
    }

    // deaths
    for (const id of this.tanks.keys()) {
      if (!receivedIds.has(id)) {
        const tank = this.tanks.get(id)!;
        if (id !== this.localPlayerId) {
          this.engine.createDeathEffect(tank.pos, tank.radius, tank.color, 'tank', undefined, tank.angle);
        }
        this.tankHealTimers.delete(id);
        this.tanks.delete(id);
      }
    }

    // bullets
    const newBulletIds = new Set(data.bullets.map((b) => b.id));
    const oldBulletIds = new Set(this.bullets.keys());
    for (const [id, bullet] of this.bullets) {
      if (!newBulletIds.has(id)) {
        this.engine.createDeathEffect(bullet.pos, bullet.radius, bullet.color, 'bullet', undefined, 0);
      }
    }

    // recoil for new bullets
    for (const bullet of data.bullets) {
      if (!oldBulletIds.has(bullet.id)) {
        const tank = this.tanks.get(bullet.ownerId);
        if (tank) tank.barrelRecoil = 1.0;
      }
    }

    this.bullets.clear();
    for (const bullet of data.bullets) {
      this.bullets.set(bullet.id, bullet);
    }

    // shapes
    const newShapeIds = new Set(data.shapes.map((s) => s.id));
    for (const [id, shape] of this.shapes) {
      if (!newShapeIds.has(id)) {
        this.engine.createDeathEffect(shape.pos, shape.radius, shape.color, 'shape', shape.shapeType, shape.angle);
        this.shapeHitTimers.delete(id);
      }
    }

    // shape death
    for (const newShape of data.shapes) {
      const oldShape = this.shapes.get(newShape.id);
      if (oldShape && newShape.health < oldShape.health) {
        this.shapeHitTimers.set(newShape.id, 0.2); // 200ms flash
      }
    }

    this.shapes.clear();
    for (const shape of data.shapes) {
      this.shapes.set(shape.id, shape);
    }
  }

  public render(
    dt: number,
    canvas: HTMLCanvasElement,
    ctx: CanvasRenderingContext2D,
    latency: number,
    deathInfo: DeathInfo | null
  ): void {
    ctx.fillStyle = '#CDCDCD';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    this.engine.grid();
    this.engine.worldBounds(this.size);
    this.engine.shapes(this.shapes, this.shapeHitTimers);
    this.engine.bullets(this.bullets);
    this.engine.tanks(this.tanks, this.tankHealTimers, this.localPlayerId);
    this.engine.deathEffects();

    if (deathInfo) {
      this.engine.deathScreen();
      return;
    }

    this.engine.ui(dt, latency, this.tanks, this.localPlayerId);
  }
}
