import {Encode, Varint} from '../tools';
import type {Join, Input, Upgrade, Evolve} from './types';

//TODO: use varint on output
import {MessageType} from '..';
export class ClientMessage {
  ping(): ArrayBuffer {
    const buf = new ArrayBuffer(1);
    new DataView(buf).setUint8(0, MessageType.Ping);
    return buf;
  }

  join(p: Join): ArrayBuffer {
    const nameBytes = new TextEncoder().encode(p.name);
    const buf = new ArrayBuffer(2 + nameBytes.length);
    const view = new DataView(buf);

    view.setUint8(0, MessageType.Join);
    view.setUint8(1, nameBytes.length);
    new Uint8Array(buf, 2).set(nameBytes);
    return buf;
  }

  leave(): ArrayBuffer {
    const buf = new ArrayBuffer(1);
    new DataView(buf).setUint8(0, MessageType.Leave);
    return buf;
  }

  input(p: Input): ArrayBuffer {
    const buf = new ArrayBuffer(4);
    const view = new DataView(buf);

    const moveXBits = Encode.moveInput(p.x) & 0b11;
    const moveYBits = Encode.moveInput(p.y) & 0b11;
    let flags = moveXBits | (moveYBits << 2);
    if (p.shooting) flags |= 1 << 4;

    view.setUint8(0, MessageType.Input);
    view.setUint8(1, flags);
    view.setUint16(2, Encode.angleU16(p.angle), true);
    return buf;
  }

  upgrade(p: Upgrade): ArrayBuffer {
    const buf = new ArrayBuffer(2);
    const view = new DataView(buf);

    view.setUint8(0, MessageType.Upgrade);
    view.setUint8(1, p.stat);
    return buf;
  }

  evolve(p: Evolve): ArrayBuffer {
    const buf = new ArrayBuffer(3);
    const view = new DataView(buf);

    view.setUint8(0, MessageType.Evolve);
    view.setUint16(1, p.mid);
    return buf;
  }
}

export type {Input};
