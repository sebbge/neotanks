import {MessageType} from '../types';
import type {TankState, BulletState, ShapeState, ShapeType} from '../types';

export class Protocol {
  //= ENCODE: client -> server

  static encodeJoin(name: string): ArrayBuffer {
    const nameBytes = new TextEncoder().encode(name);
    const buffer = new ArrayBuffer(2 + nameBytes.length);
    const view = new DataView(buffer);

    view.setUint8(0, MessageType.Join);
    view.setUint8(1, nameBytes.length);
    new Uint8Array(buffer, 2).set(nameBytes);

    return buffer;
  }

  static encodeInput(moveX: number, moveY: number, targetAngle: number, shooting: boolean): ArrayBuffer {
    const buffer = new ArrayBuffer(14);
    const view = new DataView(buffer);

    view.setUint8(0, MessageType.Input);
    view.setFloat32(1, moveX, true);
    view.setFloat32(5, moveY, true);
    view.setFloat32(9, targetAngle, true);
    view.setUint8(13, shooting ? 1 : 0);

    return buffer;
  }

  static encodeUpgrade(statIndex: number): ArrayBuffer {
    const buffer = new ArrayBuffer(2);
    const view = new DataView(buffer);

    view.setUint8(0, MessageType.Upgrade);
    view.setUint8(1, statIndex);

    return buffer;
  }

  static encodePing(): ArrayBuffer {
    const buffer = new ArrayBuffer(9);
    const view = new DataView(buffer);

    view.setUint8(0, MessageType.Ping);
    view.setBigUint64(1, BigInt(Date.now()), true);

    return buffer;
  }

  //= DECODE: server -> client
  static decode(data: ArrayBuffer): {type: number; payload: unknown} | null {
    const view = new DataView(data);
    if (data.byteLength === 0) return null;

    const type = view.getUint8(0);

    switch (type) {
      case MessageType.Welcome:
        return {
          type,
          payload: {
            playerId: view.getUint32(1, true),
            worldSize: view.getFloat32(5, true),
          },
        };

      case MessageType.WorldState:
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
      tanks.push({
        id: view.getUint32(offset, true),
        x: view.getFloat32(offset + 4, true),
        y: view.getFloat32(offset + 8, true),
        angle: view.getFloat32(offset + 12, true),
        radius: view.getFloat32(offset + 16, true),
        health: view.getFloat32(offset + 20, true),
        maxHealth: view.getFloat32(offset + 24, true),
        level: view.getUint32(offset + 28, true),
        xp: view.getUint32(offset + 32, true),
        statPoints: view.getUint8(offset + 36),
        color:
          '#' +
          view
            .getUint32(offset + 37, true)
            .toString(16)
            .padStart(6, '0'),
        name: '',
      });
      offset += 41;
    }

    // bullets
    const bulletCount = view.getUint16(offset, true);
    offset += 2;
    const bullets: BulletState[] = [];

    for (let i = 0; i < bulletCount; i++) {
      bullets.push({
        id: view.getUint32(offset, true),
        ownerId: view.getUint32(offset + 4, true),
        x: view.getFloat32(offset + 8, true),
        y: view.getFloat32(offset + 12, true),
        radius: view.getFloat32(offset + 16, true),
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
      shapes.push({
        id: view.getUint32(offset, true),
        shapeType: view.getUint8(offset + 4) as ShapeType,
        x: view.getFloat32(offset + 5, true),
        y: view.getFloat32(offset + 9, true),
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

  private static decodeDeath(view: DataView): {
    killerId: number;
    killerName: string;
    level: number;
    score: number;
    kills: number;
  } {
    const killerId = view.getUint32(1, true);
    const level = view.getUint32(5, true);
    const score = view.getUint32(9, true);
    const kills = view.getUint32(13, true);
    const nameLen = view.getUint8(17);
    const nameBytes = new Uint8Array(view.buffer, 18, nameLen);
    const killerName = new TextDecoder().decode(nameBytes);

    return {killerId, killerName, level, score, kills};
  }

  private static decodeError(view: DataView): {message: string} {
    const msgLen = view.getUint16(1, true);
    const msgBytes = new Uint8Array(view.buffer, 3, msgLen);
    return {
      message: new TextDecoder().decode(msgBytes),
    };
  }
}
