import {Err} from '@/types/result';
import {Vec2, Rect} from '@/types';

import {Tank, Shape} from '@/world/entity';
import type {Entity, TankStat} from '@/world/entity';
import {POS_SCALE, RADIUS_SCALE, FOV_SCALE} from '@/world/entity/Track';

import type {Protocol} from '.';
import {Reader} from './Wire';

export interface SnapshotSink {
  beginSnapshot(tick16: number): {tick: number; renderTick: number};
  reset(): void;
  remove(slot: number, died: boolean): void;
  spawnTank(slot: number, tick: number, kindId: number, paint: Protocol.Paint, name: string): Entity;
  spawnShape(slot: number, tick: number, sides: number, radius: number, paint: Protocol.Paint): Entity;
  spawnBullet(slot: number, tick: number, outline: Protocol.Outline, radius: number, paint: Protocol.Paint): Entity;
  entity(slot: number): Entity | undefined;
  selfSlot(slot: number | null): void;
  selfFocus(focus: InputPacket.Focus | null): void;
  selfProgress(level: number, xp: number, statPoints: number, kills: number): void;
  selfStats(stats: TankStat[]): void;
  selfFov(fov: number): void;
  selfVitals(vitals: InputPacket.Vitals): void;
  selfRadar(radar: [number, number][]): void;
  selfLeader(leader: {x: number; y: number} | null): void;
}

const HEALTH_SCALE = 100 / 255;
export class InputPacket {
  public decode(data: ArrayBuffer, sink: SnapshotSink): Decoded | null {
    if (data.byteLength === 0) throw Err.Protocol.InvalidPacket('Empty packet');
    const r = new Reader(data);
    const type = r.u8();

    switch (type) {
      case InputPacket.Opcode.Snapshot:
        this.snapshot(r, sink);
        return null;
      case InputPacket.Opcode.Welcome:
        return {type, payload: this.welcome(r)};
      case InputPacket.Opcode.Death:
        return {type, payload: this.death(r)};
      case InputPacket.Opcode.Leaderboard:
        return {type, payload: this.leaderboard(r)};
      case InputPacket.Opcode.Pong:
        return {type, payload: {tps: r.u16(), tick: r.u16()}};
      case InputPacket.Opcode.Error:
        return {type, payload: {message: r.strVar()}};
      case InputPacket.Opcode.Bases:
        return {type, payload: this.bases(r)};
      case InputPacket.Opcode.Notify:
        return {type, payload: {paint: readPaint(r), duration: r.f32(), text: r.strVar()}};
    }

    throw Err.Protocol.UnknownPacket();
  }

  private snapshot(r: Reader, sink: SnapshotSink) {
    const {Flag, Field, Kind, Outline, SelfField} = InputPacket;
    const {tick, renderTick} = sink.beginSnapshot(r.u16());
    const flags = r.u8();

    if (flags & Flag.Reset) sink.reset();

    if (flags & Flag.Removals) {
      for (let n = r.varU32(); n > 0; n--) {
        const v = r.varU32();
        sink.remove(v >>> 1, (v & 1) === 1);
      }
    }

    if (flags & Flag.Updates) {
      for (let n = r.varU32(); n > 0; n--) {
        const slot = r.varU32();
        const mask = r.varU32();
        const spawn = (mask & Field.Spawn) !== 0;

        let e: Entity | undefined;
        if (spawn) {
          const kind = r.u8();
          if (kind === Kind.Tank) e = sink.spawnTank(slot, tick, r.varU32(), readPaint(r), r.str8());
          else if (kind === Kind.Shape)
            e = sink.spawnShape(slot, tick, r.u8(), r.varU32() / RADIUS_SCALE, readPaint(r));
          else if (kind === Kind.Bullet) {
            const bits = r.u8();
            const outline = {
              sides: bits & ~(Outline.Star | Outline.Shaped | Outline.Own),
              star: (bits & Outline.Star) !== 0,
              shaped: (bits & Outline.Shaped) !== 0,
              own: (bits & Outline.Own) !== 0,
            };
            e = sink.spawnBullet(slot, tick, outline, r.varU32() / RADIUS_SCALE, readPaint(r));
          }
        } else e = sink.entity(slot);
        if (!e) throw Err.Protocol.InvalidPacket(`Unknown slot ${slot}`);

        if (mask & (Field.Pos | Field.Vel | Field.Angle)) {
          const track = e.track;
          e.beginMotion(renderTick);
          track.rebase(tick);
          if (mask & Field.Pos) {
            track.p0 = (track.p0 + r.varI32()) | 0;
            track.p1 = (track.p1 + r.varI32()) | 0;
          }
          if (mask & Field.Vel) {
            track.v0 = (track.v0 + r.varI32()) | 0;
            track.v1 = (track.v1 + r.varI32()) | 0;
          }
          if (mask & Field.Angle) {
            track.a = (track.a + r.varI32()) & 0xffff;
            if (e instanceof Shape) track.w = (track.w + r.varI32()) | 0;
          }
          e.endMotion(renderTick, spawn);
        }

        if (mask & Field.Health && !(e instanceof Tank || e instanceof Shape)) {
          throw Err.Protocol.InvalidPacket('Health on bullet');
        }
        if (mask & Field.Health) (e as Tank | Shape).setHealth(r.u8() * HEALTH_SCALE);

        if (e instanceof Tank) {
          if (mask & Field.Fire) e.fire(r.varU32());
          if (mask & Field.Level) e.setLevel(r.u8(), r.varU32() / RADIUS_SCALE);
          if (mask & Field.Model) e.setModel(r.varU32(), readPaint(r));
          if (mask & Field.Turret) {
            const turns: number[] = [];
            for (let n = r.u8(); n > 0; n--) turns.push(r.varI32());
            e.turn(turns);
          }
        }
      }
    }

    if (flags & Flag.Self) {
      const mask = r.u8();
      if (mask & SelfField.Slot) {
        const v = r.varU32();
        sink.selfSlot(v === 0 ? null : v - 1);
      }
      if (mask & SelfField.Focus) {
        const v = r.varU32();
        sink.selfFocus(v === 0 ? null : v & 1 ? {base: v >>> 1} : {slot: (v >>> 1) - 1});
      }
      if (mask & SelfField.Progress) sink.selfProgress(r.u8(), r.varU32(), r.u8(), r.varU32());
      if (mask & SelfField.Stats) {
        const stats: TankStat[] = [];
        for (let n = r.u8(); n > 0; n--) {
          const id = r.u8();
          stats[id] = {value: r.u8(), max: r.u8()};
        }
        sink.selfStats(stats);
      }
      if (mask & SelfField.View) sink.selfFov(r.varU32() / FOV_SCALE);
      if (mask & SelfField.Vitals) {
        sink.selfVitals({hp: r.varU32(), maxHp: r.varU32(), regenIn: r.varU32() / 10, shield: r.varU32() / 10});
      }
      if (mask & SelfField.Radar) {
        const radar: [number, number][] = [];
        for (let n = r.varU32(); n > 0; n--) radar.push([r.u8() / 255, r.u8() / 255]);
        sink.selfRadar(radar);
      }
      if (mask & SelfField.Leader) {
        sink.selfLeader(r.u8() ? {x: r.varI32() / POS_SCALE, y: r.varI32() / POS_SCALE} : null);
      }
    }

    if (r.remaining !== 0) throw Err.Protocol.InvalidPacket('Trailing bytes in snapshot');
  }

  private welcome(r: Reader): InputPacket.Welcome {
    const playerId = r.varU32();
    const tickRate = r.u8();
    const mode = r.str8();
    const regenDelay = r.f32();
    const pos = () => r.varI32() / POS_SCALE;
    const rect = () => new Rect(new Vec2(pos(), pos()), new Vec2(pos(), pos()));
    const worldBounds = rect();

    const xpPerLevel: number[] = [];
    for (let n = r.u8(); n > 0; n--) xpPerLevel.push(r.varU32());

    const bases: InputPacket.Base[] = [];
    for (let n = r.u8(); n > 0; n--) bases.push({team: r.optU8(), area: rect()});

    const tankDefCount = r.u8();
    const tanks: Protocol.TankDef[] = [];

    for (let i = 0; i < tankDefCount; i++) {
      const kindId = r.u16();
      const name = r.str8();
      const className = r.str8();
      const classColor = hexColor(r.u24());
      const tankClass = className ? {name: className, color: classColor} : null;
      const tags: string[] = [];
      for (let t = r.u8(); t > 0; t--) tags.push(r.str8());
      const toCount = r.u8();
      const to: {mId: number; level: number}[] = [];
      for (let f = 0; f < toCount; f++) to.push({mId: r.u16(), level: r.u8()});

      const radius = r.f32();
      const sides = r.u8();
      const bbox = {radius, sides, angle: r.f32(), star: r.u8() !== 0};

      const cannonCount = r.u8();
      const cannons: Protocol.CannonDef[] = [];
      for (let c = 0; c < cannonCount; c++) {
        const dist = new Vec2(r.f32(), r.f32());
        const angleOffset = r.f32();

        const cannonBbox = this.poly(r);
        const retract = r.f32();
        const turret = r.optU8();

        const parts: Protocol.CannonPart[] = [];
        for (let p = r.u8(); p > 0; p--) {
          const offset = new Vec2(r.f32(), r.f32());
          parts.push({offset, bbox: this.poly(r)});
        }

        cannons.push({dist, angleOffset, bbox: cannonBbox, retract, turret, parts});
      }

      const turrets: Protocol.TurretDef[] = [];
      for (let t = r.u8(); t > 0; t--) turrets.push({offset: new Vec2(r.f32(), r.f32()), radius: r.f32()});

      tanks.push({mId: kindId, name, class: tankClass, tags, to, bbox, cannons, turrets});
    }

    return {playerId, tickRate, mode, regenDelay, worldBounds, xpPerLevel, bases, defs: {tanks}};
  }

  private poly(r: Reader): Protocol.IPoly {
    const radius = r.f32();
    const vertices: Vec2[] = [];
    for (let v = r.u8(); v > 0; v--) vertices.push(new Vec2(r.f32(), r.f32()));
    return {radius, vertices};
  }

  private bases(r: Reader): InputPacket.Bases {
    const teams: (number | null)[] = [];
    for (let n = r.u8(); n > 0; n--) teams.push(r.optU8());
    return {teams};
  }

  private death(r: Reader): InputPacket.Death {
    return {
      level: r.u8(),
      score: r.varU32(),
      kills: r.varU32(),
      victimName: r.str8(),
      killerName: r.str8(),
    };
  }

  private leaderboard(r: Reader): InputPacket.Leaderboard {
    const players = r.u16();
    const entries: InputPacket.LeaderEntry[] = [];
    for (let n = r.u8(); n > 0; n--) {
      entries.push({
        id: r.varU32(),
        mid: r.varU32(),
        paint: readPaint(r),
        level: r.u8(),
        score: r.varU32(),
        name: r.str8(),
      });
    }
    return {players, entries};
  }
}

function readPaint(r: Reader): Protocol.Paint {
  const {Paint} = InputPacket;
  const tag = r.u8();
  if (tag === Paint.Auto) return {kind: 'auto'};
  if (tag === Paint.Own) return {kind: 'own'};
  if (tag === Paint.Team) return {kind: 'team', team: r.u8()};
  if (tag === Paint.Rgb) return {kind: 'rgb', rgb: r.u24()};
  throw Err.Protocol.InvalidPacket(`Unknown paint ${tag}`);
}

const colorCache = new Map<number, string>();
export function hexColor(rgb: number): string {
  let hex = colorCache.get(rgb);
  if (hex === undefined) {
    hex = '#' + rgb.toString(16).padStart(6, '0');
    colorCache.set(rgb, hex);
  }
  return hex;
}

export namespace InputPacket {
  export const Opcode = {
    Welcome: 0x01,
    Snapshot: 0x02,
    Death: 0x03,
    Leaderboard: 0x04,
    Pong: 0x05,
    Error: 0x06,
    Bases: 0x07,
    Notify: 0x08,
  } as const;

  export const Flag = {Reset: 1 << 0, Removals: 1 << 1, Updates: 1 << 2, Self: 1 << 3} as const;
  export const Kind = {Tank: 0, Shape: 1, Bullet: 2} as const;
  export const Outline = {Star: 1 << 7, Shaped: 1 << 6, Own: 1 << 5} as const;
  export const Paint = {Auto: 0, Own: 1, Team: 2, Rgb: 3} as const;
  export const Field = {
    Pos: 1 << 0,
    Vel: 1 << 1,
    Angle: 1 << 2,
    Health: 1 << 3,
    Fire: 1 << 4,
    Spawn: 1 << 5,
    Turret: 1 << 6,
    Level: 1 << 7,
    Model: 1 << 8,
  } as const;
  export const SelfField = {
    Slot: 1 << 0,
    Progress: 1 << 1,
    Stats: 1 << 2,
    View: 1 << 3,
    Focus: 1 << 4,
    Vitals: 1 << 5,
    Radar: 1 << 6,
    Leader: 1 << 7,
  } as const;

  export interface Pong {
    tps: number;
    tick: number;
  }
  export interface Death {
    victimName: string;
    killerName: string;
    level: number;
    score: number;
    kills: number;
  }
  export interface LeaderEntry {
    id: number;
    mid: number;
    name: string;
    paint: Protocol.Paint;
    level: number;
    score: number;
  }
  export interface Leaderboard {
    players: number;
    entries: LeaderEntry[];
  }
  export interface Error {
    message: string;
  }
  export interface Bases {
    teams: (number | null)[];
  }
  export interface Notify {
    paint: Protocol.Paint;
    duration: number;
    text: string;
  }
  export interface Welcome {
    playerId: number;
    tickRate: number;
    mode: string;
    regenDelay: number;
    worldBounds: Rect;
    xpPerLevel: number[];
    bases: Base[];
    defs: {tanks: Protocol.TankDef[]};
  }
  export interface Base {
    team: number | null;
    area: Rect;
  }
  export type Focus = {slot: number} | {base: number};
  export interface Vitals {
    hp: number;
    maxHp: number;
    regenIn: number;
    shield: number;
  }
}

type PacketMap = {
  [InputPacket.Opcode.Welcome]: InputPacket.Welcome;
  [InputPacket.Opcode.Death]: InputPacket.Death;
  [InputPacket.Opcode.Leaderboard]: InputPacket.Leaderboard;
  [InputPacket.Opcode.Pong]: InputPacket.Pong;
  [InputPacket.Opcode.Error]: InputPacket.Error;
  [InputPacket.Opcode.Bases]: InputPacket.Bases;
  [InputPacket.Opcode.Notify]: InputPacket.Notify;
};
export type Decoded<K extends keyof PacketMap = keyof PacketMap> = {
  [P in K]: {type: P; payload: PacketMap[P]};
}[K];
