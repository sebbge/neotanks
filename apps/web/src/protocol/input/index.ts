import {Decode, Varint} from '../tools';
import type {Payload, Death, Delta, Init, Error, PlayerJoined, PlayerLeft, WorldState} from './types';
import {MessageType, type TankRenderDef, type CannonRenderDef} from '..';

import {Vec2} from '@/types';
import {Tank, Bullet, Shape} from '@/game/entity';

export class ServerMessage {
  decode(data: ArrayBuffer): {type: number; payload: Payload} | null {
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

    const playerIdRes = Varint.readU32(view, offset);
    const playerId = playerIdRes.value;
    offset = playerIdRes.offset;

    const minXRes = Decode.posVi(view, offset);
    const minX = minXRes.value;
    offset = minXRes.offset;
    const minYRes = Decode.posVi(view, offset);
    const minY = minYRes.value;
    offset = minYRes.offset;
    const maxXRes = Decode.posVi(view, offset);
    const maxX = maxXRes.value;
    offset = maxXRes.offset;
    const maxYRes = Decode.posVi(view, offset);
    const maxY = maxYRes.value;
    offset = maxYRes.offset;

    const worldBounds = {min: {x: minX, y: minY}, max: {x: maxX, y: maxY}};

    // defs
    const tankDefCount = view.getUint8(offset);
    offset += 1;
    const tanks: TankRenderDef[] = [];

    for (let i = 0; i < tankDefCount; i++) {
      const kindId = view.getUint16(offset, true);
      offset += 2;

      const radius = view.getFloat32(offset, true);
      offset += 4;
      const sides = view.getUint8(offset);
      offset += 1;
      const bbox = {radius, sides};

      const cannonCount = view.getUint8(offset);
      offset += 1;
      const cannons: CannonRenderDef[] = [];

      for (let c = 0; c < cannonCount; c++) {
        const distX = view.getFloat32(offset, true);
        offset += 4;
        const distY = view.getFloat32(offset, true);
        offset += 4;
        const angleOffset = view.getFloat32(offset, true);
        offset += 4;

        const barrelLength = view.getFloat32(offset, true);
        offset += 4;
        const barrelWidth = view.getFloat32(offset, true);
        offset += 4;
        const retract = view.getFloat32(offset, true);
        offset += 4;

        const bulletRadius = view.getFloat32(offset, true);
        offset += 4;
        const bulletSides = view.getUint8(offset);
        offset += 1;
        const bulletBbox = {radius: bulletRadius, sides: bulletSides};

        cannons.push({dist: new Vec2(distX, distY), angleOffset, barrelLength, barrelWidth, retract, bulletBbox});
      }

      tanks.push({kindId, bbox, cannons});
    }

    const world = this.worldState(view, offset);
    return {playerId, worldBounds, defs: {tanks}, world};
  }

  private worldState(view: DataView, startOffset: number): WorldState {
    let offset = startOffset;

    // tanks
    const tankCountRes = Varint.readU32(view, offset);
    const tankCount = tankCountRes.value;
    offset = tankCountRes.offset;
    const tanks: Tank[] = [];

    for (let i = 0; i < tankCount; i++) {
      const tank = new Tank(view, offset);
      tanks.push(tank);
      offset = tank.endOffset;
    }

    // bullets
    const bulletCountRes = Varint.readU32(view, offset);
    const bulletCount = bulletCountRes.value;
    offset = bulletCountRes.offset;
    const bullets: Bullet[] = [];

    for (let i = 0; i < bulletCount; i++) {
      const bullet = new Bullet(view, offset);
      bullets.push(bullet);
      offset = bullet.endOffset;
    }

    // shapes
    const shapeCountRes = Varint.readU32(view, offset);
    const shapeCount = shapeCountRes.value;
    offset = shapeCountRes.offset;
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

    const tanksUpdatedRes = Varint.readU32(view, offset);
    const tanksUpdatedCount = tanksUpdatedRes.value;
    offset = tanksUpdatedRes.offset;
    const tanksUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < tanksUpdatedCount; i++) {
      const idRes = Varint.readU32(view, offset);
      const id = idRes.value;
      offset = idRes.offset;
      const mask = view.getUint8(offset);
      offset += 1;
      let fields: any = {};

      if (mask & 0x01) {
        const xRes = Decode.posVi(view, offset);
        const x = xRes.value;
        offset = xRes.offset;
        const yRes = Decode.posVi(view, offset);
        const y = yRes.value;
        offset = yRes.offset;
        fields.pos = new Vec2(x, y);
      }
      if (mask & 0x02) {
        const aRes = Decode.angleU16(view, offset);
        fields.angle = aRes.value;
        offset = aRes.offset;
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
        fields.recoil = view.getFloat32(offset, true);
        offset += 4;
        fields.level = view.getUint8(offset);
        offset += 1;
        const xpRes = Varint.readU32(view, offset);
        fields.xp = xpRes.value;
        offset = xpRes.offset;
        fields.statPoints = view.getUint8(offset);
        offset += 1;
      }
      if (mask & 0x10) {
        fields.kindId = view.getUint16(offset, true);
        offset += 2;
        const colorRes = Decode.colorU32(view, offset);
        fields.color = colorRes.value;
        offset = colorRes.offset;
        fields.radius = view.getFloat32(offset, true);
        offset += 4;
        fields.sides = view.getUint8(offset);
        offset += 1;
      }

      if (mask === TANK_FULL_MASK) {
        fields = new Tank({
          id,
          kindId: fields.kindId,
          pos: fields.pos,
          angle: fields.angle,
          radius: fields.radius,
          fov: fields.fov,
          recoil: fields.recoil,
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

    const tanksRemovedRes = Varint.readU32(view, offset);
    const tanksRemovedCount = tanksRemovedRes.value;
    offset = tanksRemovedRes.offset;
    const tanksRemoved: number[] = [];
    for (let i = 0; i < tanksRemovedCount; i++) {
      const ridRes = Varint.readU32(view, offset);
      tanksRemoved.push(ridRes.value);
      offset = ridRes.offset;
    }

    const bulletsUpdatedRes = Varint.readU32(view, offset);
    const bulletsUpdatedCount = bulletsUpdatedRes.value;
    offset = bulletsUpdatedRes.offset;
    const bulletsUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < bulletsUpdatedCount; i++) {
      const idRes = Varint.readU32(view, offset);
      const id = idRes.value;
      offset = idRes.offset;
      const mask = view.getUint8(offset);
      offset += 1;
      let fields: any = {};

      if (mask & 0x01) {
        const xRes = Decode.posVi(view, offset);
        const x = xRes.value;
        offset = xRes.offset;
        const yRes = Decode.posVi(view, offset);
        const y = yRes.value;
        offset = yRes.offset;
        fields.pos = new Vec2(x, y);
      }
      if (mask & 0x02) {
        const aRes = Decode.angleU16(view, offset);
        fields.angle = aRes.value;
        offset = aRes.offset;
      }
      if (mask & 0x04) {
        const colorRes = Decode.colorU32(view, offset);
        fields.color = colorRes.value;
        offset = colorRes.offset;
        fields.radius = view.getFloat32(offset, true);
        offset += 4;
        fields.sides = view.getUint8(offset);
        offset += 1;
        const ownerRes = Varint.readU32(view, offset);
        fields.ownerId = ownerRes.value;
        offset = ownerRes.offset;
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

    const bulletsRemovedRes = Varint.readU32(view, offset);
    const bulletsRemovedCount = bulletsRemovedRes.value;
    offset = bulletsRemovedRes.offset;
    const bulletsRemoved: number[] = [];
    for (let i = 0; i < bulletsRemovedCount; i++) {
      const ridRes = Varint.readU32(view, offset);
      bulletsRemoved.push(ridRes.value);
      offset = ridRes.offset;
    }

    const shapesUpdatedRes = Varint.readU32(view, offset);
    const shapesUpdatedCount = shapesUpdatedRes.value;
    offset = shapesUpdatedRes.offset;
    const shapesUpdated: Array<{id: number; mask: number; fields: any}> = [];
    for (let i = 0; i < shapesUpdatedCount; i++) {
      const idRes = Varint.readU32(view, offset);
      const id = idRes.value;
      offset = idRes.offset;
      const mask = view.getUint8(offset);
      offset += 1;
      let fields: any = {};

      if (mask & 0x01) {
        const xRes = Decode.posVi(view, offset);
        const x = xRes.value;
        offset = xRes.offset;
        const yRes = Decode.posVi(view, offset);
        const y = yRes.value;
        offset = yRes.offset;
        fields.pos = new Vec2(x, y);
      }
      if (mask & 0x02) {
        const aRes = Decode.angleU16(view, offset);
        fields.angle = aRes.value;
        offset = aRes.offset;
      }
      if (mask & 0x04) {
        fields.health = view.getFloat32(offset, true);
        offset += 4;
        fields.maxHealth = view.getFloat32(offset, true);
        offset += 4;
      }
      if (mask & 0x08) {
        const colorRes = Decode.colorU32(view, offset);
        fields.color = colorRes.value;
        offset = colorRes.offset;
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

    const shapesRemovedRes = Varint.readU32(view, offset);
    const shapesRemovedCount = shapesRemovedRes.value;
    offset = shapesRemovedRes.offset;
    const shapesRemoved: number[] = [];
    for (let i = 0; i < shapesRemovedCount; i++) {
      const ridRes = Varint.readU32(view, offset);
      shapesRemoved.push(ridRes.value);
      offset = ridRes.offset;
    }

    return {tanksUpdated, tanksRemoved, bulletsUpdated, bulletsRemoved, shapesUpdated, shapesRemoved};
  }

  private playerLeft(view: DataView): PlayerLeft {
    const idRes = Varint.readU32(view, 1);
    return {id: idRes.value};
  }

  private playerJoined(view: DataView): PlayerJoined {
    let offset = 1;
    const idRes = Varint.readU32(view, offset);
    const id = idRes.value;
    offset = idRes.offset;

    const xRes = Decode.posVi(view, offset);
    const x = xRes.value;
    offset = xRes.offset;
    const yRes = Decode.posVi(view, offset);
    const y = yRes.value;
    offset = yRes.offset;

    const nameLen = view.getUint8(offset);
    offset += 1;
    const nameBytes = new Uint8Array(view.buffer, offset, nameLen);
    const name = new TextDecoder().decode(nameBytes);

    return {id, x, y, name};
  }

  private death(view: DataView): Death {
    let offset = 1;
    const victimRes = Varint.readU32(view, offset);
    const victimId = victimRes.value;
    offset = victimRes.offset;
    const killerRes = Varint.readU32(view, offset);
    const killerId = killerRes.value;
    offset = killerRes.offset;

    const level = view.getUint8(offset);
    offset += 1;

    const scoreRes = Varint.readU32(view, offset);
    const score = scoreRes.value;
    offset = scoreRes.offset;

    const killsRes = Varint.readU32(view, offset);
    const kills = killsRes.value;
    offset = killsRes.offset;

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
    const lenRes = Varint.readU32(view, offset);
    const msgLen = lenRes.value;
    offset = lenRes.offset;
    const msgBytes = new Uint8Array(view.buffer, offset, msgLen);
    return {message: new TextDecoder().decode(msgBytes)};
  }
}

export type {Death};
