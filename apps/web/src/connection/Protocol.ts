import type {Vec2} from '@/types';
import type {TankState, BulletState, ShapeState, ShapeType, Death} from '@/game/models';

export const MessageType = {
  // output
  Ping: 0x01,
  Join: 0x02,
  Input: 0x03,
  Upgrade: 0x04,
  Leave: 0x05,

  // input
  Pong: 0x10,
  Welcome: 0x11,
  World: 0x12,
  PlayerJoined: 0x13,
  PlayerLeft: 0x14,
  Death: 0x15,
  Error: 0xff,
} as const;

export class Protocol {
  // encoding
  static encodeJoin(name: string): ArrayBuffer {
    const nameBytes = new TextEncoder().encode(name);
    const buf = new ArrayBuffer(2 + nameBytes.length);
    const view = new DataView(buf);

    view.setUint8(0, MessageType.Join);
    view.setUint8(1, nameBytes.length);
    new Uint8Array(buf, 2).set(nameBytes);

    return buf;
  }

  static encodeInput(moveX: number, moveY: number, targetAngle: number, shooting: boolean): ArrayBuffer {
    const buf = new ArrayBuffer(14);
    const view = new DataView(buf);

    view.setUint8(0, MessageType.Input);
    view.setFloat32(1, moveX, true);
    view.setFloat32(5, moveY, true);
    view.setFloat32(9, targetAngle, true);
    view.setUint8(13, shooting ? 1 : 0);

    return buf;
  }

  static encodeUpgrade(statIndex: number): ArrayBuffer {
    const buf = new ArrayBuffer(2);
    const view = new DataView(buf);

    view.setUint8(0, MessageType.Upgrade);
    view.setUint8(1, statIndex);

    return buf;
  }

  static encodePing(): ArrayBuffer {
    const buf = new ArrayBuffer(9);
    const view = new DataView(buf);

    view.setUint8(0, MessageType.Ping);
    view.setBigUint64(1, BigInt(Date.now()), true);

    return buf;
  }

  // decoding

  static decode(data: ArrayBuffer): {type: number; payload: unknown} | null {
    const view = new DataView(data);
    if (data.byteLength === 0) return null;

    const type = view.getUint8(0);

    switch (type) {
      case MessageType.Welcome: {
        return {
          type,
          payload: {
            playerId: view.getUint32(1, true),
            worldBounds: {
              min: {x: view.getFloat32(5, true), y: view.getFloat32(9, true)},
              max: {x: view.getFloat32(13, true), y: view.getFloat32(17, true)},
            },
          },
        };
      }

      case MessageType.World:
        return {
          type,
          payload: this.decodeWorldState(view),
        };

      case MessageType.PlayerJoined:
        return {
          type,
          payload: this.decodePlayerJoined(view),
        };

      case MessageType.PlayerLeft:
        return {
          type,
          payload: {
            id: view.getUint32(1, true),
          },
        };

      case MessageType.Pong:
        return {
          type,
          payload: {
            timestamp: Number(view.getBigUint64(1, true)),
            latency: Date.now() - Number(view.getBigUint64(1, true)),
          },
        };

      case MessageType.Death:
        return {
          type,
          payload: this.decodeDeath(view),
        };

      case MessageType.Error:
        return {
          type,
          payload: this.decodeError(view),
        };

      default:
        console.warn('Unknown message type:', type);
        return null;
    }
  }

  private static decodeWorldState(view: DataView): {tanks: TankState[]; bullets: BulletState[]; shapes: ShapeState[]} {
    let offset = 1;

    // tanks
    const tankCount = view.getUint16(offset, true);
    offset += 2;
    const tanks: TankState[] = [];

    for (let i = 0; i < tankCount; i++) {
      const id = view.getUint32(offset, true);
      const x = view.getFloat32(offset + 4, true);
      const y = view.getFloat32(offset + 8, true);
      const pos: Vec2 = {x, y};
      tanks.push({
        id,
        pos,
        angle: view.getFloat32(offset + 12, true),
        radius: view.getFloat32(offset + 16, true),
        fov: view.getFloat32(offset + 20, true),
        health: view.getFloat32(offset + 24, true),
        maxHealth: view.getFloat32(offset + 28, true),
        level: view.getUint32(offset + 32, true),
        xp: view.getUint32(offset + 36, true),
        statPoints: view.getUint8(offset + 40),
        color:
          '#' +
          view
            .getUint32(offset + 41, true)
            .toString(16)
            .padStart(6, '0'),
        name: '',
      });
      offset += 45;
    }

    // bullets
    const bulletCount = view.getUint16(offset, true);
    offset += 2;
    const bullets: BulletState[] = [];

    for (let i = 0; i < bulletCount; i++) {
      const id = view.getUint32(offset, true);
      const ownerId = view.getUint32(offset + 4, true);
      const x = view.getFloat32(offset + 8, true);
      const y = view.getFloat32(offset + 12, true);
      const pos: Vec2 = {x, y};
      const radius = view.getFloat32(offset + 16, true);

      bullets.push({
        id,
        ownerId,
        pos,
        radius,
        color:
          '#' +
          view
            .getUint32(offset + 20, true)
            .toString(16)
            .padStart(6, '0'),
      });
      offset += 24;
    }

    // shapes
    const shapeCount = view.getUint16(offset, true);
    offset += 2;
    const shapes: ShapeState[] = [];

    for (let i = 0; i < shapeCount; i++) {
      const id = view.getUint32(offset, true);
      const shapeType = view.getUint8(offset + 4) as ShapeType;
      const x = view.getFloat32(offset + 5, true);
      const y = view.getFloat32(offset + 9, true);
      const pos: Vec2 = {x, y};
      shapes.push({
        id,
        shapeType,
        pos,
        angle: view.getFloat32(offset + 13, true),
        radius: view.getFloat32(offset + 17, true),
        health: view.getFloat32(offset + 21, true),
        maxHealth: view.getFloat32(offset + 25, true),
        color:
          '#' +
          view
            .getUint32(offset + 29, true)
            .toString(16)
            .padStart(6, '0'),
      });
      offset += 33;
    }

    return {tanks, bullets, shapes};
  }

  private static decodePlayerJoined(view: DataView): {id: number; name: string; x: number; y: number} {
    const id = view.getUint32(1, true);
    const x = view.getFloat32(5, true);
    const y = view.getFloat32(9, true);

    const nameLen = view.getUint8(13);
    const nameBytes = new Uint8Array(view.buffer, 14, nameLen);
    const name = new TextDecoder().decode(nameBytes);

    return {id, x, y, name};
  }

  private static decodeDeath(view: DataView): Death {
    const victimId = view.getUint32(1, true);
    const killerId = view.getUint32(5, true);
    const level = view.getUint32(9, true);
    const score = view.getUint32(13, true);
    const kills = view.getUint32(17, true);

    let offset = 21;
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

  private static decodeError(view: DataView): {message: string} {
    const msgLen = view.getUint16(1, true);
    const msgBytes = new Uint8Array(view.buffer, 3, msgLen);
    return {
      message: new TextDecoder().decode(msgBytes),
    };
  }
}
