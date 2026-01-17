import {Err} from '@/types/result';
import type {Vec2} from '@/types';

import {InputPacket} from './Input';
import {OutputPacket} from './Output';

class VarintTool {
  public readU32(view: DataView, offset: number): {value: number; offset: number} {
    let result = 0;
    let shift = 0;

    for (let i = 0; i < 5; i++) {
      if (offset >= view.byteLength) throw Err.Protocol.InvalidPacket('Varint u32 out of bounds');
      const byte = view.getUint8(offset++);

      result |= (byte & 0x7f) << shift;
      if ((byte & 0x80) === 0) {
        return {value: result >>> 0, offset};
      }

      shift += 7;
    }

    throw Err.Protocol.InvalidPacket('Varint u32 too long');
  }

  public readI32(view: DataView, offset: number): {value: number; offset: number} {
    const uRes = this.readU32(view, offset);
    const u = uRes.value >>> 0;
    const v = ((u >>> 1) ^ -(u & 1)) | 0; // zigzag
    return {value: v, offset: uRes.offset};
  }
}

export class Protocol {
  public in: Protocol.Packet.Input;
  public out: Protocol.Packet.Output;

  private static varint: Protocol.Tools.Varint = new VarintTool();

  constructor() {
    this.in = new Protocol.Packet.Input(Protocol.varint);
    this.out = new Protocol.Packet.Output(Protocol.varint);
  }
}
export namespace Protocol {
  export namespace Packet {
    export import Input = InputPacket;
    export import Output = OutputPacket;
  }

  export namespace Tools {
    export type Varint = VarintTool;
  }

  export interface RPoly {
    radius: number;
    sides: number;
  }
  export interface IPoly {
    radius: number;
    vertices: Vec2[];
  }
  export interface CannonDef {
    dist: Vec2;
    angleOffset: number;
    bbox: IPoly;
    retract: number;
    bulletBbox: RPoly;
  }
  export interface Evolution {
    mId: number;
    level: number;
  }
  export interface TankDef {
    mId: number;
    to: Evolution[];
    bbox: RPoly;
    cannons: CannonDef[];
  }
  export interface Defs {
    tanks: TankDef[];
  }
}
