import {hexColor, type SnapshotSink} from '@/controller/Protocol';
import {Vec2} from '@/types';

import {type Entities, type Entity, type TankStat, Tank, Bullet, Shape} from '@/world/entity';
import {NetClock} from './clock';

export class SelfState {
  public slot: number | null = null;
  public level = 1;
  public xp = 0;
  public statPoints = 0;
  public stats: TankStat[] = [];
  public fov = 0.55;

  public reset() {
    this.slot = null;
    this.level = 1;
    this.xp = 0;
    this.statPoints = 0;
    this.stats = [];
    this.fov = 0.55;
  }
}

export class Updater implements SnapshotSink {
  public clock = new NetClock();
  public self = new SelfState();
  private renderTickAtPacket = 0;

  constructor(private entities: Entities) {}

  public renderTick(now: number = performance.now()): number {
    return this.clock.renderTick(now);
  }

  public clear() {
    this.entities.clear();
    this.self.reset();
    this.clock.reset();
  }

  public selfTank(): Tank | undefined {
    if (this.self.slot === null) return undefined;
    const e = this.entities.get(this.self.slot);
    return e instanceof Tank ? e : undefined;
  }

  // sink
  public beginSnapshot(tick16: number) {
    const now = performance.now();
    const tick = this.clock.onSnapshot(tick16, now);
    this.renderTickAtPacket = this.clock.renderTick(now);
    return {tick, renderTick: this.renderTickAtPacket};
  }

  public reset() {
    this.entities.clear();
    this.self.reset();
  }

  public remove(slot: number, died: boolean) {
    const e = this.entities.take(slot);
    if (!e || !died) return;

    if (e instanceof Bullet) {
      this.entities.addFX({
        pos: e.pos,
        vel: new Vec2(e.track.velX(this.clock.rate), e.track.velY(this.clock.rate)),
        radius: e.radius,
        color: e.color,
        type: 'bullet',
        sides: e.sides,
        angle: Math.atan2(e.track.v1, e.track.v0),
        alpha: 1,
        scale: 1,
        lifetime: 0,
        maxLifetime: 0.15,
      });
      return;
    }

    e.dying = true;
    e.health = 0;
    this.entities.dying.push(e);
  }

  public spawnTank(slot: number, tick: number, kindId: number, color: number, name: string): Entity {
    const tank = new Tank(slot, tick, kindId, hexColor(color), name);
    tank.isSelf = slot === this.self.slot;
    this.entities.put(tank);
    return tank;
  }

  public spawnShape(slot: number, tick: number, sides: number, radius: number, color: number): Entity {
    const shape = new Shape(slot, tick, sides, radius, hexColor(color));
    this.entities.put(shape);
    return shape;
  }

  public spawnBullet(slot: number, tick: number, sides: number, radius: number, color: number): Entity {
    const bullet = new Bullet(slot, tick, sides, radius, hexColor(color));
    this.entities.put(bullet);
    return bullet;
  }

  public entity(slot: number): Entity | undefined {
    return this.entities.get(slot);
  }

  public selfSlot(slot: number | null) {
    const prev = this.selfTank();
    if (prev) prev.isSelf = false;
    this.self.slot = slot;
    const next = this.selfTank();
    if (next) next.isSelf = true;
  }

  public selfProgress(level: number, xp: number, statPoints: number) {
    this.self.level = level;
    this.self.xp = xp;
    this.self.statPoints = statPoints;
  }

  public selfStats(stats: TankStat[]) {
    this.self.stats = stats;
  }

  public selfFov(fov: number) {
    this.self.fov = fov;
  }

  //
  public locals(dt: number) {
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

    const dying = this.entities.dying;
    for (let i = dying.length - 1; i >= 0; i--) {
      const e = dying[i]!;
      if (Math.abs(e.healthBar.getValue()) >= 1) continue;

      const tank = e instanceof Tank;
      this.entities.addFX({
        pos: e.pos,
        vel: new Vec2(e.track.velX(this.clock.rate), e.track.velY(this.clock.rate)),
        radius: e.radius,
        color: e.color,
        type: tank ? 'tank' : 'shape',
        sides: e instanceof Shape ? e.sides : undefined,
        angle: e.angle,
        alpha: 1,
        scale: 1,
        lifetime: 0,
        maxLifetime: tank ? 0.4 : 0.3,
      });
      dying.splice(i, 1);
    }
  }
}
