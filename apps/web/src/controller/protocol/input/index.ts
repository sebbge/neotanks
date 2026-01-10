import {Decode, Varint} from '../tools';
import type {Death, Delta, Init, Error, PlayerJoined, PlayerLeft, WorldState, Decoded} from './types';
import {MessageType, type TankDef, type CannonDef} from '..';

import {Vec2, Rect} from '@/types';
import {Tank, Bullet, Shape} from '@/game/world/entity';

export class ServerMessage {
  decode(data: ArrayBuffer): Decoded | null {
    if (data.byteLength === 0) return null;
    const view = new DataView(data);
    const type = view.getUint8(0);

    switch (type) {
      case MessageType.Init:
        return {type, payload: this.init(view)};
      case MessageType.Delta:
        return {type, payload: this.delta(view)};
      case MessageType.PlayerJoined:
        return {type, payload: this.playerJoined(view)};
      case MessageType.PlayerLeft:
        return {type, payload: this.playerLeft(view)};
      case MessageType.Pong:
        return {type, payload: null};
      case MessageType.Death:
        return {type, payload: this.death(view)};
      case MessageType.Error:
        return {type, payload: this.error(view)};
      default:
        return null;
    }
  }

  private init(view: DataView): Init {
    let offset = 1;

    const playerIdDec = Varint.readU32(view, offset);
    const playerId = playerIdDec.value;
    offset = playerIdDec.offset;

    const minXDec = Decode.posVi(view, offset);
    const minX = minXDec.value;
    offset = minXDec.offset;
    const minYDec = Decode.posVi(view, offset);
    const minY = minYDec.value;
    offset = minYDec.offset;
    const maxXDec = Decode.posVi(view, offset);
    const maxX = maxXDec.value;
    offset = maxXDec.offset;
    const maxYDec = Decode.posVi(view, offset);
    const maxY = maxYDec.value;
    offset = maxYDec.offset;

    const worldBounds = new Rect(new Vec2(minX, minY), new Vec2(maxX, maxY));

    // defs
    const tankDefCount = view.getUint8(offset);
    offset += 1;
    const tanks: TankDef[] = [];

    for (let i = 0; i < tankDefCount; i++) {
      const kindId = view.getUint16(offset, true);
      offset += 2;

      const toCount = view.getUint8(offset);
      offset += 1;
      const to: {mId: number; level: number}[] = [];
      for (let f = 0; f < toCount; f++) {
        const mId = view.getUint16(offset, true);
        offset += 2;
        const level = view.getUint32(offset, true);
        offset += 4;
        to.push({mId, level});
      }

      const radius = view.getFloat32(offset, true);
      offset += 4;
      const sides = view.getUint8(offset);
      offset += 1;
      const bbox = {radius, sides};

      const cannonCount = view.getUint8(offset);
      offset += 1;
      const cannons: CannonDef[] = [];

      for (let c = 0; c < cannonCount; c++) {
        const distX = view.getFloat32(offset, true);
        offset += 4;
        const distY = view.getFloat32(offset, true);
        offset += 4;
        const angleOffset = view.getFloat32(offset, true);
        offset += 4;

        const bboxRadius = view.getFloat32(offset, true);
        offset += 4;
        const vertCount = view.getUint8(offset);
        offset += 1;
        const vertices: Vec2[] = [];
        for (let v = 0; v < vertCount; v++) {
          const x = view.getFloat32(offset, true);
          offset += 4;
          const y = view.getFloat32(offset, true);
          offset += 4;
          vertices.push(new Vec2(x, y));
        }
        const bbox = {radius: bboxRadius, vertices};
        const retract = view.getFloat32(offset, true);
        offset += 4;

        const bulletRadius = view.getFloat32(offset, true);
        offset += 4;
        const bulletSides = view.getUint8(offset);
        offset += 1;
        const bulletBbox = {radius: bulletRadius, sides: bulletSides};

        cannons.push({dist: new Vec2(distX, distY), angleOffset, bbox, retract, bulletBbox});
      }

      tanks.push({mId: kindId, to, bbox, cannons});
    }

    const world = this.worldState(view, offset);
    return {playerId, worldBounds, defs: {tanks}, world};
  }

  private worldState(view: DataView, startOffset: number): WorldState {
    let offset = startOffset;

    // tanks
    const tankCountDec = Varint.readU32(view, offset);
    const tankCount = tankCountDec.value;
    offset = tankCountDec.offset;
    const tanks: Tank[] = [];

    for (let i = 0; i < tankCount; i++) {
      const tank = new Tank(view, offset);
      tanks.push(tank);
      offset = tank.endOffset;
    }

    // bullets
    const bulletCountDec = Varint.readU32(view, offset);
    const bulletCount = bulletCountDec.value;
    offset = bulletCountDec.offset;
    const bullets: Bullet[] = [];

    for (let i = 0; i < bulletCount; i++) {
      const bullet = new Bullet(view, offset);
      bullets.push(bullet);
      offset = bullet.endOffset;
    }

    // shapes
    const shapeCountDec = Varint.readU32(view, offset);
    const shapeCount = shapeCountDec.value;
    offset = shapeCountDec.offset;
    const shapes: Shape[] = [];

    for (let i = 0; i < shapeCount; i++) {
      const shape = new Shape(view, offset);
      shapes.push(shape);
      offset = shape.endOffset;
    }

    return {tanks, bullets, shapes};
  }

  private delta(view: DataView): Delta {
    let offset = 1;

    const TANK_FULL_MASK = 0x1f;
    const BULLET_FULL_MASK = 0x07;
    const SHAPE_FULL_MASK = 0x0f;

    const tanksUpdatedDec = Varint.readU32(view, offset);
    const tanksUpdatedCount = tanksUpdatedDec.value;
    offset = tanksUpdatedDec.offset;
    const tanksUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < tanksUpdatedCount; i++) {
      const idDec = Varint.readU32(view, offset);
      const id = idDec.value;
      offset = idDec.offset;
      const mask = view.getUint8(offset);
      offset += 1;
      let fields: any = {};

      if (mask & 0x01) {
        const xDec = Decode.posVi(view, offset);
        const x = xDec.value;
        offset = xDec.offset;
        const yDec = Decode.posVi(view, offset);
        const y = yDec.value;
        offset = yDec.offset;
        fields.pos = new Vec2(x, y);
      }
      if (mask & 0x02) {
        const aDec = Decode.angleU16(view, offset);
        fields.angle = aDec.value;
        offset = aDec.offset;
      }
      if (mask & 0x04) {
        fields.health = view.getFloat32(offset, true);
        offset += 4;
        fields.maxHealth = view.getFloat32(offset, true);
        offset += 4;
      }
      if (mask & 0x08) {
        fields.fov = view.getFloat32(offset, true);
        offset += 4;
        const recoilsCount = view.getUint8(offset);
        offset += 1;
        fields.recoils = [];
        for (let i = 0; i < recoilsCount; i++) {
          fields.recoils.push(view.getFloat32(offset, true));
          offset += 4;
        }
        fields.level = view.getUint8(offset);
        offset += 1;
        const xpDec = Varint.readU32(view, offset);
        fields.xp = xpDec.value;
        offset = xpDec.offset;
        fields.statPoints = view.getUint8(offset);
        offset += 1;
      }
      if (mask & 0x10) {
        fields.kindId = view.getUint16(offset, true);
        offset += 2;
        const colorDec = Decode.colorU32(view, offset);
        fields.color = colorDec.value;
        offset = colorDec.offset;
        fields.radius = view.getFloat32(offset, true);
        offset += 4;
        fields.sides = view.getUint8(offset);
        offset += 1;
      }

      if (mask === TANK_FULL_MASK) {
        fields = new Tank({
          id,
          name: '',
          kindId: fields.kindId,
          pos: fields.pos,
          angle: fields.angle,
          radius: fields.radius,
          fov: fields.fov,
          recoils: fields.recoils,
          health: fields.health,
          maxHealth: fields.maxHealth,
          level: fields.level,
          xp: fields.xp,
          statPoints: fields.statPoints,
          color: fields.color,
          sides: fields.sides,
        });
      }

      tanksUpdated.push({id, mask, fields});
    }

    const tanksRemovedDec = Varint.readU32(view, offset);
    const tanksRemovedCount = tanksRemovedDec.value;
    offset = tanksRemovedDec.offset;
    const tanksRemoved: number[] = [];
    for (let i = 0; i < tanksRemovedCount; i++) {
      const ridDec = Varint.readU32(view, offset);
      tanksRemoved.push(ridDec.value);
      offset = ridDec.offset;
    }

    const bulletsUpdatedDec = Varint.readU32(view, offset);
    const bulletsUpdatedCount = bulletsUpdatedDec.value;
    offset = bulletsUpdatedDec.offset;
    const bulletsUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < bulletsUpdatedCount; i++) {
      const idDec = Varint.readU32(view, offset);
      const id = idDec.value;
      offset = idDec.offset;
      const mask = view.getUint8(offset);
      offset += 1;
      let fields: any = {};

      if (mask & 0x01) {
        const xDec = Decode.posVi(view, offset);
        const x = xDec.value;
        offset = xDec.offset;
        const yDec = Decode.posVi(view, offset);
        const y = yDec.value;
        offset = yDec.offset;
        fields.pos = new Vec2(x, y);
      }
      if (mask & 0x02) {
        const aDec = Decode.angleU16(view, offset);
        fields.angle = aDec.value;
        offset = aDec.offset;
      }
      if (mask & 0x04) {
        const colorDec = Decode.colorU32(view, offset);
        fields.color = colorDec.value;
        offset = colorDec.offset;
        fields.radius = view.getFloat32(offset, true);
        offset += 4;
        fields.sides = view.getUint8(offset);
        offset += 1;
        const ownerDec = Varint.readU32(view, offset);
        fields.ownerId = ownerDec.value;
        offset = ownerDec.offset;
      }

      if (mask === BULLET_FULL_MASK) {
        fields = new Bullet({
          id,
          ownerId: fields.ownerId,
          pos: fields.pos,
          angle: fields.angle,
          radius: fields.radius,
          color: fields.color,
          sides: fields.sides,
        });
      }

      bulletsUpdated.push({id, mask, fields});
    }

    const bulletsRemovedDec = Varint.readU32(view, offset);
    const bulletsRemovedCount = bulletsRemovedDec.value;
    offset = bulletsRemovedDec.offset;
    const bulletsRemoved: number[] = [];
    for (let i = 0; i < bulletsRemovedCount; i++) {
      const ridDec = Varint.readU32(view, offset);
      bulletsRemoved.push(ridDec.value);
      offset = ridDec.offset;
    }

    const shapesUpdatedDec = Varint.readU32(view, offset);
    const shapesUpdatedCount = shapesUpdatedDec.value;
    offset = shapesUpdatedDec.offset;
    const shapesUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < shapesUpdatedCount; i++) {
      const idDec = Varint.readU32(view, offset);
      const id = idDec.value;
      offset = idDec.offset;
      const mask = view.getUint8(offset);
      offset += 1;
      let fields: any = {};

      if (mask & 0x01) {
        const xDec = Decode.posVi(view, offset);
        const x = xDec.value;
        offset = xDec.offset;
        const yDec = Decode.posVi(view, offset);
        const y = yDec.value;
        offset = yDec.offset;
        fields.pos = new Vec2(x, y);
      }
      if (mask & 0x02) {
        const aDec = Decode.angleU16(view, offset);
        fields.angle = aDec.value;
        offset = aDec.offset;
      }
      if (mask & 0x04) {
        fields.health = view.getFloat32(offset, true);
        offset += 4;
        fields.maxHealth = view.getFloat32(offset, true);
        offset += 4;
      }
      if (mask & 0x08) {
        const colorDec = Decode.colorU32(view, offset);
        fields.color = colorDec.value;
        offset = colorDec.offset;
        fields.radius = view.getFloat32(offset, true);
        offset += 4;
        fields.sides = view.getUint8(offset);
        offset += 1;
      }

      if (mask === SHAPE_FULL_MASK) {
        fields = new Shape({
          id,
          pos: fields.pos,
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

    const shapesRemovedDec = Varint.readU32(view, offset);
    const shapesRemovedCount = shapesRemovedDec.value;
    offset = shapesRemovedDec.offset;
    const shapesRemoved: number[] = [];
    for (let i = 0; i < shapesRemovedCount; i++) {
      const ridDec = Varint.readU32(view, offset);
      shapesRemoved.push(ridDec.value);
      offset = ridDec.offset;
    }

    return {tanksUpdated, tanksRemoved, bulletsUpdated, bulletsRemoved, shapesUpdated, shapesRemoved};
  }

  private playerLeft(view: DataView): PlayerLeft {
    const idDec = Varint.readU32(view, 1);
    return {id: idDec.value};
  }

  private playerJoined(view: DataView): PlayerJoined {
    let offset = 1;
    const idDec = Varint.readU32(view, offset);
    const id = idDec.value;
    offset = idDec.offset;

    const xDec = Decode.posVi(view, offset);
    const x = xDec.value;
    offset = xDec.offset;
    const yDec = Decode.posVi(view, offset);
    const y = yDec.value;
    offset = yDec.offset;

    const nameLen = view.getUint8(offset);
    offset += 1;
    const nameBytes = new Uint8Array(view.buffer, offset, nameLen);
    const name = new TextDecoder().decode(nameBytes);

    return {id, x, y, name};
  }

  private death(view: DataView): Death {
    let offset = 1;
    const victimDec = Varint.readU32(view, offset);
    const victimId = victimDec.value;
    offset = victimDec.offset;
    const killerDec = Varint.readU32(view, offset);
    const killerId = killerDec.value;
    offset = killerDec.offset;

    const level = view.getUint8(offset);
    offset += 1;

    const scoreDec = Varint.readU32(view, offset);
    const score = scoreDec.value;
    offset = scoreDec.offset;

    const killsDec = Varint.readU32(view, offset);
    const kills = killsDec.value;
    offset = killsDec.offset;

    const victimNameLen = view.getUint8(offset);
    offset += 1;
    const victimNameBytes = new Uint8Array(view.buffer, offset, victimNameLen);
    const victimName = new TextDecoder().decode(victimNameBytes);
    offset += victimNameLen;

    const killerNameLen = view.getUint8(offset);
    offset += 1;
    const killerNameBytes = new Uint8Array(view.buffer, offset, killerNameLen);
    const killerName = new TextDecoder().decode(killerNameBytes);

    return {victimId, victimName, killerId, killerName, level, score, kills};
  }

  private error(view: DataView): Error {
    let offset = 1;
    const lenDec = Varint.readU32(view, offset);
    const msgLen = lenDec.value;
    offset = lenDec.offset;
    const msgBytes = new Uint8Array(view.buffer, offset, msgLen);
    return {message: new TextDecoder().decode(msgBytes)};
  }
}

export type {Death};
export * from './types';
