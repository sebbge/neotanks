import type {Protocol, SnapshotSink} from '@/controller/Protocol';
import {paintColor} from '@/world/palette';
import {Vec2} from '@/types';

import {type Entities, type Entity, type TankStat, Tank, Bullet, Shape} from '@/world/entity';
import {NetClock} from './clock';

const FX_TANK = 0.4;
const FX_SHAPE = 0.3;
const FX_BULLET = 0.15;

export class SelfState {
  public slot: number | null = null;
  public focus: Protocol.Packet.Input.Focus | null = null;
  public level = 1;
  public xp = 0;
  public statPoints = 0;
  public kills = 0;
  public stats: TankStat[] = [];
  public fov = 0.55;
  public vitals: Protocol.Packet.Input.Vitals | null = null;
  public radar: [number, number][] = [];
  public leader: {x: number; y: number} | null = null;

  public reset() {
    this.slot = null;
    this.focus = null;
    this.level = 1;
    this.xp = 0;
    this.statPoints = 0;
    this.kills = 0;
    this.stats = [];
    this.fov = 0.55;
    this.vitals = null;
    this.radar = [];
    this.leader = null;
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

    this.entities.addFX({
      entity: e,
      vel: new Vec2(e.track.velX(this.clock.rate), e.track.velY(this.clock.rate)),
      lifetime: 0,
      maxLifetime: e instanceof Tank ? FX_TANK : e instanceof Shape ? FX_SHAPE : FX_BULLET,
    });
  }

  public spawnTank(slot: number, tick: number, kindId: number, paint: Protocol.Paint, name: string): Entity {
    const tank = new Tank(slot, tick, kindId, paintColor(paint), name);
    tank.setPaint(paint);
    tank.isSelf = slot === this.self.slot;
    this.entities.put(tank);
    return tank;
  }

  public spawnShape(slot: number, tick: number, sides: number, radius: number, paint: Protocol.Paint): Entity {
    const shape = new Shape(slot, tick, sides, radius, paintColor(paint));
    this.entities.put(shape);
    return shape;
  }

  public spawnBullet(
    slot: number,
    tick: number,
    outline: Protocol.Outline,
    radius: number,
    paint: Protocol.Paint
  ): Entity {
    const bullet = new Bullet(slot, tick, outline, radius, paintColor(paint));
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

  public selfFocus(focus: Protocol.Packet.Input.Focus | null) {
    this.self.focus = focus;
  }

  public selfProgress(level: number, xp: number, statPoints: number, kills: number) {
    this.self.level = level;
    this.self.xp = xp;
    this.self.statPoints = statPoints;
    this.self.kills = kills;
  }

  public selfStats(stats: TankStat[]) {
    this.self.stats = stats;
  }

  public selfFov(fov: number) {
    this.self.fov = fov;
  }

  public selfVitals(vitals: Protocol.Packet.Input.Vitals) {
    this.self.vitals = vitals;
  }

  public selfRadar(radar: [number, number][]) {
    this.self.radar = radar;
  }

  public selfLeader(leader: {x: number; y: number} | null) {
    this.self.leader = leader;
  }

  //
  public locals(dt: number) {
    const drag = Math.pow(0.1, dt);
    for (const [id, effect] of this.entities.deathFX) {
      effect.lifetime += dt;
      const pos = effect.entity.pos;
      pos.x += effect.vel.x * dt;
      pos.y += effect.vel.y * dt;
      effect.vel.x *= drag;
      effect.vel.y *= drag;
      if (effect.lifetime >= effect.maxLifetime) this.entities.deathFX.delete(id);
    }
  }
}
