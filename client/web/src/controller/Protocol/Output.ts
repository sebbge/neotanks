import type {Vec2} from '@/types';

import {Writer, type Bytes} from './Wire';

export class OutputPacket {
  public ping(): Bytes {
    return new Writer(1).u8(OutputPacket.Opcode.Ping).bytes();
  }

  public join(p: OutputPacket.Join): Bytes {
    return new Writer(32).u8(OutputPacket.Opcode.Join).str8(p.name).bytes();
  }

  public input(p: OutputPacket.Input): Bytes {
    const {Flag} = OutputPacket;
    const moving = p.move.x !== 0 || p.move.y !== 0;
    const flags =
      (moving ? Flag.Move : 0) |
      (p.leftClick ? Flag.Left : 0) |
      (p.rightClick ? Flag.Right : 0) |
      (p.auto ? Flag.Auto : 0);
    const out = new Writer(13).u8(OutputPacket.Opcode.Input).u8(flags);
    if (moving) out.u8(Math.round((Math.atan2(p.move.y, p.move.x) / (Math.PI * 2)) * 256));
    return out.varI32(p.dx).varI32(p.dy).bytes();
  }

  public upgrade(p: OutputPacket.Upgrade): Bytes {
    return new Writer(2).u8(OutputPacket.Opcode.Upgrade).u8(p.stat).bytes();
  }

  public evolve(p: OutputPacket.Evolve): Bytes {
    return new Writer(4).u8(OutputPacket.Opcode.Evolve).varU32(p.mid).bytes();
  }

  public lobby(p: OutputPacket.Lobby): Bytes {
    return new Writer(32).u8(OutputPacket.Opcode.Lobby).str8(p.id).bytes();
  }
}
export namespace OutputPacket {
  export const Opcode = {
    Ping: 0x00,
    Join: 0x01,
    Input: 0x02,
    Upgrade: 0x03,
    Evolve: 0x04,
    Lobby: 0x05,
  } as const;

  export const Flag = {Move: 1 << 0, Left: 1 << 1, Right: 1 << 2, Auto: 1 << 3} as const;

  export interface Join {
    name: string;
  }
  export interface Input {
    move: Vec2;
    dx: number;
    dy: number;
    leftClick: boolean;
    rightClick: boolean;
    auto: boolean;
  }
  export interface Upgrade {
    stat: number;
  }
  export interface Evolve {
    mid: number;
  }
  export interface Lobby {
    id: string;
  }
}
