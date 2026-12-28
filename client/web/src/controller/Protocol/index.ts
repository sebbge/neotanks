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
    angle: number;
    star: boolean;
  }
  export interface IPoly {
    radius: number;
    vertices: Vec2[];
  }
  export interface CannonPart {
    offset: Vec2;
    bbox: IPoly;
  }
  export interface CannonDef {
    dist: Vec2;
    angleOffset: number;
    bbox: IPoly;
    retract: number;
    turret: number | null;
    parts: CannonPart[];
  }
  export interface TurretDef {
    offset: Vec2;
    radius: number;
  }
  export interface Evolution {
    mId: number;
    level: number;
  }
  export interface TankClass {
    name: string;
    color: string;
  }
  export interface TankDef {
    mId: number;
    name: string;
    class: TankClass | null;
    tags: string[];
    to: Evolution[];
    bbox: RPoly;
    cannons: CannonDef[];
    turrets: TurretDef[];
  }
  export interface Defs {
    tanks: TankDef[];
  }
  export interface Outline {
    sides: number;
    star: boolean;
    shaped: boolean;
    own: boolean;
  }
  export type Paint = {kind: 'auto'} | {kind: 'own'} | {kind: 'team'; team: number} | {kind: 'rgb'; rgb: number};
}

export type {SnapshotSink} from './Input';
export type {Bytes} from './Wire';
export {hexColor} from './Input';
