import {Writer, type Bytes} from './Wire';

export class OutputPacket {
  private move = (v: number) => (v < -0.5 ? 0b00 : v > 0.5 ? 0b10 : 0b01);

  public ping(): Bytes {
    return new Writer(1).u8(OutputPacket.Opcode.Ping).bytes();
  }

  public join(p: OutputPacket.Join): Bytes {
    return new Writer(32).u8(OutputPacket.Opcode.Join).str8(p.name).bytes();
  }

  public input(p: OutputPacket.Input): Bytes {
    const flags =
      (this.move(p.x) & 0b11) |
      ((this.move(p.y) & 0b11) << 2) |
      (p.leftClick ? 16 : 0) |
      (p.rightClick ? 32 : 0) |
      (p.auto ? 64 : 0);
    return new Writer(12).u8(OutputPacket.Opcode.Input).u8(flags).varI32(p.dx).varI32(p.dy).bytes();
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

  export interface Join {
    name: string;
  }
  export interface Input {
    x: number;
    y: number;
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
