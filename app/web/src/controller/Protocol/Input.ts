import {Err} from '@/types/result';
import {Vec2, Rect} from '@/types';

import {Tank, Bullet, Shape} from '@/world/entity';

import type {Protocol} from '.';
export class InputPacket {
  constructor(private varint: Protocol.Tools.Varint) {}

  public decode(data: ArrayBuffer): Decoded {
    if (data.byteLength === 0) throw Err.Protocol.InvalidPacket('Empty packet');
    const view = new DataView(data);
    const type = view.getUint8(0);
    const r = new Reader(view, this.varint, 1);

    switch (type) {
      case InputPacket.Opcode.Pong:
        return {type, payload: this.pong(r)};
      case InputPacket.Opcode.PlayerJoined:
        return {type, payload: this.playerJoined(r)};
      case InputPacket.Opcode.PlayerLeft:
        return {type, payload: this.playerLeft(r)};
      case InputPacket.Opcode.Delta:
        return {type, payload: this.delta(r)};
      case InputPacket.Opcode.Death:
        return {type, payload: this.death(r)};
      case InputPacket.Opcode.Error:
        return {type, payload: this.error(r)};
      case InputPacket.Opcode.Welcome:
        return {type, payload: this.welcome(r)};
    }

    throw Err.Protocol.UnknownPacket;
  }

  private pong(r: Reader): InputPacket.Pong {
    return {playerId: r.vu32(), tps: r.u16()};
  }

  private welcome(r: Reader): InputPacket.Welcome {
    const playerId = r.vu32();
    const worldBounds = new Rect(new Vec2(r.pos(), r.pos()), new Vec2(r.pos(), r.pos()));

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
        const bulletBbox = {radius: r.f32(), sides: r.u8()};

        cannons.push({dist, angleOffset, bbox: cannonBbox, retract, bulletBbox});
      }

      tanks.push({mId: kindId, to, bbox, cannons});
    }

    return {playerId, worldBounds, defs: {tanks}};
  }

  private delta(r: Reader): InputPacket.Delta {
    const TANK_FULL_MASK = 0x7f;
    const BULLET_FULL_MASK = 0x03;
    const SHAPE_FULL_MASK = 0x0f;

    // tanks+
    const tanksUpdatedCount = r.vu32();
    const tanksUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < tanksUpdatedCount; i++) {
      const id = r.vu32();
      const mask = r.u8();
      let fields: any = {};

      if (mask & 0x01) {
        fields.pos = new Vec2(r.pos(), r.pos());
        fields.vel = new Vec2(r.f32(), r.f32());
      }
      if (mask & 0x02) fields.angle = r.angle();
      if (mask & 0x04) {
        const recoilsCount = r.u8();
        fields.recoils = [];
        for (let j = 0; j < recoilsCount; j++) fields.recoils.push(r.f32());
      }
      if (mask & 0x08) {
        fields.health = r.f32();
      }
      if (mask & 0x10) {
        fields.level = r.u8();
        fields.xp = r.vu32();
        fields.statPoints = r.u8();
        const statsCount = r.u8();
        fields.stats = [];
        for (let j = 0; j < statsCount; j++) {
          const statId = r.u8();
          fields.stats[statId] = {value: r.u8(), max: r.u8()};
        }
      }
      if (mask & 0x20) {
        fields.maxHealth = r.f32();
        fields.fov = r.f32();
      }
      if (mask & 0x40) {
        fields.kindId = r.u16();
        fields.color = r.color();
        fields.radius = r.f32();
        fields.sides = r.u8();
      }

      if (mask === TANK_FULL_MASK) {
        fields = new Tank({
          id,
          name: '',
          kindId: fields.kindId,
          pos: fields.pos,
          vel: fields.vel,
          angle: fields.angle,
          radius: fields.radius,
          fov: fields.fov,
          recoils: fields.recoils,
          health: fields.health,
          maxHealth: fields.maxHealth,
          level: fields.level,
          xp: fields.xp,
          statPoints: fields.statPoints,
          stats: fields.stats,
          color: fields.color,
          sides: fields.sides,
        });
      }

      tanksUpdated.push({id, mask, fields});
    }

    // tanks-
    const tanksRemovedCount = r.vu32();
    const tanksRemoved: number[] = [];
    for (let i = 0; i < tanksRemovedCount; i++) tanksRemoved.push(r.vu32());

    // bullets+
    const bulletsUpdatedCount = r.vu32();
    const bulletsUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < bulletsUpdatedCount; i++) {
      const id = r.vu32();
      const mask = r.u8();
      let fields: any = {};

      if (mask & 0x01) {
        fields.pos = new Vec2(r.pos(), r.pos());
        fields.vel = new Vec2(r.f32(), r.f32());
      }
      if (mask & 0x02) {
        fields.color = r.color();
        fields.radius = r.f32();
        fields.sides = r.u8();
        fields.ownerId = r.vu32();
      }

      if (mask === BULLET_FULL_MASK) {
        fields = new Bullet({
          id,
          ownerId: fields.ownerId,
          pos: fields.pos,
          vel: fields.vel,
          radius: fields.radius,
          color: fields.color,
          sides: fields.sides,
        });
      }

      bulletsUpdated.push({id, mask, fields});
    }

    // bullets-
    const bulletsRemovedCount = r.vu32();
    const bulletsRemoved: number[] = [];
    for (let i = 0; i < bulletsRemovedCount; i++) bulletsRemoved.push(r.vu32());

    // shapes+
    const shapesUpdatedCount = r.vu32();
    const shapesUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < shapesUpdatedCount; i++) {
      const id = r.vu32();
      const mask = r.u8();
      let fields: any = {};

      if (mask & 0x01) {
        fields.pos = new Vec2(r.pos(), r.pos());
        fields.vel = new Vec2(r.f32(), r.f32());
      }
      if (mask & 0x02) fields.angle = r.angle();
      if (mask & 0x04) {
        fields.health = r.f32();
        fields.maxHealth = r.f32();
      }
      if (mask & 0x08) {
        fields.color = r.color();
        fields.radius = r.f32();
        fields.sides = r.u8();
      }

      if (mask === SHAPE_FULL_MASK) {
        fields = new Shape({
          id,
          pos: fields.pos,
          vel: fields.vel,
          angle: fields.angle,
          radius: fields.radius,
          color: fields.color,
          sides: fields.sides,
          health: fields.health,
          maxHealth: fields.maxHealth,
        });
      }

      shapesUpdated.push({id, mask, fields});
    }

    // shapes-
    const shapesRemovedCount = r.vu32();
    const shapesRemoved: number[] = [];
    for (let i = 0; i < shapesRemovedCount; i++) shapesRemoved.push(r.vu32());

    return {tanksUpdated, tanksRemoved, bulletsUpdated, bulletsRemoved, shapesUpdated, shapesRemoved};
  }

  private playerLeft(r: Reader): InputPacket.PlayerLeft {
    return {id: r.vu32()};
  }

  private playerJoined(r: Reader): InputPacket.PlayerJoined {
    return {id: r.vu32(), x: r.pos(), y: r.pos(), name: r.utf8(r.u8())};
  }

  private death(r: Reader): InputPacket.Death {
    return {
      victimId: r.vu32(),
      killerId: r.vu32(),
      level: r.u8(),
      score: r.vu32(),
      kills: r.vu32(),
      victimName: r.utf8(r.u8()),
      killerName: r.utf8(r.u8()),
    };
  }

  private error(r: Reader): InputPacket.Error {
    return {message: r.utf8(r.vu32())};
  }
}
export namespace InputPacket {
  export const Opcode = {
    Pong: 0x07,
    PlayerJoined: 0x08,
    PlayerLeft: 0x09,
    Delta: 0x0b,
    Death: 0x0c,
    Error: 0x0d,
    Welcome: 0x0e,
  } as const;

  export interface PlayerJoined {
    id: number;
    name: string;
    x: number;
    y: number;
  }
  export interface PlayerLeft {
    id: number;
  }
  export interface Pong {
    playerId: number;
    tps: number;
  }
  type UpdatedEntity<T> = {id: number; mask: number; fields: Partial<T> | T};
  export interface Delta {
    tanksUpdated: Array<UpdatedEntity<Tank>>;
    tanksRemoved: number[];
    bulletsUpdated: Array<UpdatedEntity<Bullet>>;
    bulletsRemoved: number[];
    shapesUpdated: Array<UpdatedEntity<Shape>>;
    shapesRemoved: number[];
  }
  export interface Death {
    victimId: number;
    victimName: string;
    killerId: number;
    killerName: string;
    level: number;
    score: number;
    kills: number;
  }
  export interface Error {
    message: string;
  }
  export interface Welcome {
    playerId: number;
    worldBounds: Rect;
    defs: {tanks: Protocol.TankDef[]};
  }
}

type PacketMap = {
  [InputPacket.Opcode.Welcome]: InputPacket.Welcome;
  [InputPacket.Opcode.Delta]: InputPacket.Delta;
  [InputPacket.Opcode.PlayerJoined]: InputPacket.PlayerJoined;
  [InputPacket.Opcode.PlayerLeft]: InputPacket.PlayerLeft;
  [InputPacket.Opcode.Pong]: InputPacket.Pong;
  [InputPacket.Opcode.Death]: InputPacket.Death;
  [InputPacket.Opcode.Error]: InputPacket.Error;
};
export type Decoded<K extends keyof PacketMap = keyof PacketMap> = {
  type: K;
  payload: PacketMap[K];
};

class Reader {
  private readonly POS_SCALE = 64;
  private readonly TAU = Math.PI * 2;

  constructor(
    private view: DataView,
    private varint: Protocol.Tools.Varint,
    public offset = 0
  ) {}

  public u8() {
    return this.view.getUint8(this.offset++);
  }
  public u16() {
    const v = this.view.getUint16(this.offset, true);
    this.offset += 2;
    return v;
  }
  public u32() {
    const v = this.view.getUint32(this.offset, true);
    this.offset += 4;
    return v;
  }
  public f32() {
    const v = this.view.getFloat32(this.offset, true);
    this.offset += 4;
    return v;
  }

  public vu32() {
    const {value, offset} = this.varint.readU32(this.view, this.offset);
    this.offset = offset;
    return value;
  }

  public pos() {
    const {value, offset} = this.varint.readI32(this.view, this.offset);
    this.offset = offset;
    return value / this.POS_SCALE;
  }

  public angle() {
    return (this.u16() / 65535) * this.TAU - Math.PI;
  }

  public color() {
    return '#' + this.u32().toString(16).padStart(6, '0');
  }

  public utf8(len: number) {
    const s = new TextDecoder().decode(new Uint8Array(this.view.buffer, this.view.byteOffset + this.offset, len));
    this.offset += len;
    return s;
  }
}
