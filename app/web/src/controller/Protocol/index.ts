import type {Vec2} from '@/types';

import {InputPacket} from './Input';
import {OutputPacket} from './Output';

export class Protocol {
  public in: Protocol.Packet.Input = new Protocol.Packet.Input();
  public out: Protocol.Packet.Output = new Protocol.Packet.Output();
}
export namespace Protocol {
  export namespace Packet {
    export import Input = InputPacket;
    export import Output = OutputPacket;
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

export type {SnapshotSink} from './Input';
export type {Bytes} from './Wire';
export {hexColor} from './Input';
