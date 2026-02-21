import type {Protocol} from '.';
export class OutputPacket {
  public readonly TAU = Math.PI * 2;
  private move = (v: number) => (v < -0.5 ? 0b00 : v > 0.5 ? 0b10 : 0b01);
  private angle = (val: number) => {
    let a = val % this.TAU;
    if (a <= -Math.PI) a += this.TAU;
    else if (a > Math.PI) a -= this.TAU;
    return Math.max(0, Math.min(65535, Math.round(((a + Math.PI) / this.TAU) * 65535)));
  };

  constructor(private varint: Protocol.Tools.Varint) {}

  public ping(): ArrayBufferLike {
    return new Writer(1).u8(OutputPacket.Opcode.Ping).out();
  }

  public join(p: OutputPacket.Join): ArrayBufferLike {
    const name = new TextEncoder().encode(p.name);
    return new Writer(2 + name.length).u8(OutputPacket.Opcode.Join).u8(name.length).bytes(name).out();
  }

  public leave(): ArrayBufferLike {
    return new Writer(1).u8(OutputPacket.Opcode.Leave).out();
  }

  public input(p: OutputPacket.Input): ArrayBufferLike {
    const flags =
      (this.move(p.x) & 0b11) | ((this.move(p.y) & 0b11) << 2) | (p.leftClick ? 16 : 0) | (p.rightClick ? 32 : 0);
    return new Writer(12)
      .u8(OutputPacket.Opcode.Input)
      .u8(flags)
      .u16(this.angle(p.angle))
      .f32(p.mouseX)
      .f32(p.mouseY)
      .out();
  }

  public upgrade(p: OutputPacket.Upgrade): ArrayBufferLike {
    return new Writer(2).u8(OutputPacket.Opcode.Upgrade).u8(p.stat).out();
  }

  public evolve(p: OutputPacket.Evolve): ArrayBufferLike {
    return new Writer(3).u8(OutputPacket.Opcode.Evolve).u16(p.mid).out();
  }
}
export namespace OutputPacket {
  export const Opcode = {
    Ping: 0x00,
    Join: 0x01,
    Leave: 0x02,
    Input: 0x03,
    Upgrade: 0x04,
    Evolve: 0x05,
  } as const;

  export interface Join {
    name: string;
  }
  export interface Input {
    x: number;
    y: number;
    angle: number;
    leftClick: boolean;
    rightClick: boolean;
    mouseX: number;
    mouseY: number;
  }
  export interface Upgrade {
    stat: number;
  }
  export interface Evolve {
    mid: number;
  }
}

class Writer {
  private view: DataView;
  private offset = 0;
  constructor(size: number) {
    this.view = new DataView(new ArrayBuffer(size));
  }
  public u8(v: number): this {
    this.view.setUint8(this.offset++, v);
    return this;
  }
  public u16(v: number): this {
    this.view.setUint16(this.offset, v, true);
    this.offset += 2;
    return this;
  }
  public f32(v: number): this {
    this.view.setFloat32(this.offset, v, true);
    this.offset += 4;
    return this;
  }
  public bytes(v: Uint8Array): this {
    new Uint8Array(this.view.buffer).set(v, this.offset);
    this.offset += v.length;
    return this;
  }
  public out(): ArrayBufferLike {
    return this.view.buffer;
  }
}
