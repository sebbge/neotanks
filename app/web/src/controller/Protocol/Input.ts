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
  spawnTank(slot: number, tick: number, kindId: number, color: number, name: string): Entity;
  spawnShape(slot: number, tick: number, sides: number, radius: number, color: number): Entity;
  spawnBullet(slot: number, tick: number, sides: number, radius: number, color: number): Entity;
  entity(slot: number): Entity | undefined;
  selfSlot(slot: number | null): void;
  selfProgress(level: number, xp: number, statPoints: number): void;
  selfStats(stats: TankStat[]): void;
  selfFov(fov: number): void;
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
    }

    throw Err.Protocol.UnknownPacket();
  }

  private snapshot(r: Reader, sink: SnapshotSink) {
    const {Flag, Field, Kind, SelfField} = InputPacket;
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
        const mask = r.u8();
        const spawn = (mask & Field.Spawn) !== 0;

        let e: Entity | undefined;
        if (spawn) {
          const kind = r.u8();
          if (kind === Kind.Tank) e = sink.spawnTank(slot, tick, r.varU32(), r.u24(), r.str8());
          else if (kind === Kind.Shape) e = sink.spawnShape(slot, tick, r.u8(), r.varU32() / RADIUS_SCALE, r.u24());
          else if (kind === Kind.Bullet) e = sink.spawnBullet(slot, tick, r.u8(), r.varU32() / RADIUS_SCALE, r.u24());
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
          if (mask & Field.Model) e.setModel(r.varU32());
        }
      }
    }

    if (flags & Flag.Self) {
      const mask = r.u8();
      if (mask & SelfField.Slot) {
        const v = r.varU32();
        sink.selfSlot(v === 0 ? null : v - 1);
      }
      if (mask & SelfField.Progress) sink.selfProgress(r.u8(), r.varU32(), r.u8());
      if (mask & SelfField.Stats) {
        const stats: TankStat[] = [];
        for (let n = r.u8(); n > 0; n--) {
          const id = r.u8();
          stats[id] = {value: r.u8(), max: r.u8()};
        }
        sink.selfStats(stats);
      }
      if (mask & SelfField.View) sink.selfFov(r.varU32() / FOV_SCALE);
    }

    if (r.remaining !== 0) throw Err.Protocol.InvalidPacket('Trailing bytes in snapshot');
  }

  private welcome(r: Reader): InputPacket.Welcome {
    const playerId = r.varU32();
    const tickRate = r.u8();
    const pos = () => r.varI32() / POS_SCALE;
    const worldBounds = new Rect(new Vec2(pos(), pos()), new Vec2(pos(), pos()));

    const xpPerLevel: number[] = [];
    for (let n = r.u8(); n > 0; n--) xpPerLevel.push(r.varU32());

    const tankDefCount = r.u8();
    const tanks: Protocol.TankDef[] = [];

    for (let i = 0; i < tankDefCount; i++) {
      const kindId = r.u16();
      const toCount = r.u8();
      const to: {mId: number; level: number}[] = [];
      for (let f = 0; f < toCount; f++) to.push({mId: r.u16(), level: r.u8()});

      const radius = r.f32();
      const sides = r.u8();
      const bbox = {radius, sides};

      const cannonCount = r.u8();
      const cannons: Protocol.CannonDef[] = [];
      for (let c = 0; c < cannonCount; c++) {
        const dist = new Vec2(r.f32(), r.f32());
        const angleOffset = r.f32();

        const cRadius = r.f32();
        const vertCount = r.u8();
        const vertices: Vec2[] = [];
        for (let v = 0; v < vertCount; v++) vertices.push(new Vec2(r.f32(), r.f32()));
        const cannonBbox = {radius: cRadius, vertices};

        const retract = r.f32();

        cannons.push({dist, angleOffset, bbox: cannonBbox, retract});
      }

      tanks.push({mId: kindId, to, bbox, cannons});
    }

    return {playerId, tickRate, worldBounds, xpPerLevel, defs: {tanks}};
  }

  private death(r: Reader): InputPacket.Death {
    const killerSlot = r.varU32();
    return {
      killerSlot: killerSlot === 0 ? null : killerSlot - 1,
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
      entries.push({id: r.varU32(), color: hexColor(r.u24()), level: r.u8(), score: r.varU32(), name: r.str8()});
    }
    return {players, entries};
  }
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
  } as const;

  export const Flag = {Reset: 1 << 0, Removals: 1 << 1, Updates: 1 << 2, Self: 1 << 3} as const;
  export const Kind = {Tank: 0, Shape: 1, Bullet: 2} as const;
  export const Field = {
    Pos: 1 << 0,
    Vel: 1 << 1,
    Angle: 1 << 2,
    Health: 1 << 3,
    Fire: 1 << 4,
    Level: 1 << 5,
    Model: 1 << 6,
    Spawn: 1 << 7,
  } as const;
  export const SelfField = {Slot: 1 << 0, Progress: 1 << 1, Stats: 1 << 2, View: 1 << 3} as const;

  export interface Pong {
    tps: number;
    tick: number;
  }
  export interface Death {
    killerSlot: number | null;
    victimName: string;
    killerName: string;
    level: number;
    score: number;
    kills: number;
  }
  export interface LeaderEntry {
    id: number;
    name: string;
    color: string;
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
  export interface Welcome {
    playerId: number;
    tickRate: number;
    worldBounds: Rect;
    xpPerLevel: number[];
    defs: {tanks: Protocol.TankDef[]};
  }
}

type PacketMap = {
  [InputPacket.Opcode.Welcome]: InputPacket.Welcome;
  [InputPacket.Opcode.Death]: InputPacket.Death;
  [InputPacket.Opcode.Leaderboard]: InputPacket.Leaderboard;
  [InputPacket.Opcode.Pong]: InputPacket.Pong;
  [InputPacket.Opcode.Error]: InputPacket.Error;
};
export type Decoded<K extends keyof PacketMap = keyof PacketMap> = {
  [P in K]: {type: P; payload: PacketMap[P]};
}[K];
