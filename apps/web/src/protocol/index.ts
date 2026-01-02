import type {Vec2} from '@/types';

import {ServerMessage} from './input';
import {ClientMessage} from './output';

export const MessageType = {
  // output
  Ping: 0x00,
  Join: 0x01,
  Leave: 0x02,
  Input: 0x03,
  Upgrade: 0x04,
  // input
  Pong: 0x07,
  PlayerJoined: 0x08,
  PlayerLeft: 0x09,
  Init: 0x0a,
  Delta: 0x0b,
  Death: 0x0c,
  Error: 0x0d,
} as const;

export class Protocol {
  client: ClientMessage;
  server: ServerMessage;

  constructor() {
    this.client = new ClientMessage();
    this.server = new ServerMessage();
  }
}

// render defs
export interface BBoxDef {
  radius: number;
  sides: number;
}

export interface IPolyDef {
  radius: number;
  vertices: Vec2[];
}

export interface CannonRenDef {
  dist: Vec2;
  angleOffset: number;
  bbox: IPolyDef;
  retract: number;
  bulletBbox: BBoxDef;
}

export interface TankRenDef {
  mId: number;
  fromMId: number[];
  bbox: BBoxDef;
  cannons: CannonRenDef[];
}

export interface RenderDefs {
  tanks: TankRenDef[];
}
