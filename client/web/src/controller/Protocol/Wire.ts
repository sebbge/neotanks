import {Err} from '@/types/result';

const textDecoder = new TextDecoder();
const textEncoder = new TextEncoder();

export type Bytes = Uint8Array<ArrayBuffer>;

export const zigzag = (v: number): number => ((v << 1) ^ (v >> 31)) >>> 0;
export const unzigzag = (v: number): number => (v >>> 1) ^ -(v & 1);

export class Reader {
  private view: DataView;

  constructor(
    buffer: ArrayBuffer,
    public offset = 0
  ) {
    this.view = new DataView(buffer);
  }

  public get remaining(): number {
    return this.view.byteLength - this.offset;
  }

  public u8(): number {
    return this.view.getUint8(this.offset++);
  }

  public optU8(): number | null {
    const v = this.u8();
    return v === 0xff ? null : v;
  }

  public u16(): number {
    const v = this.view.getUint16(this.offset, true);
    this.offset += 2;
    return v;
  }

  public u24(): number {
    const v = this.view.getUint16(this.offset, true) | (this.view.getUint8(this.offset + 2) << 16);
    this.offset += 3;
    return v;
  }

  public f32(): number {
    const v = this.view.getFloat32(this.offset, true);
    this.offset += 4;
    return v;
  }

  public varU32(): number {
    let result = 0;
    for (let shift = 0; shift < 35; shift += 7) {
      const byte = this.view.getUint8(this.offset++);
      result |= (byte & 0x7f) << shift;
      if ((byte & 0x80) === 0) return result >>> 0;
    }
    throw Err.Protocol.InvalidPacket('Varint too long');
  }

  public varI32(): number {
    return unzigzag(this.varU32());
  }

  public str8(): string {
    return this.text(this.u8());
  }

  public strVar(): string {
    return this.text(this.varU32());
  }

  private text(len: number): string {
    if (len > this.remaining) throw Err.Protocol.InvalidPacket('String out of bounds');
    const s = textDecoder.decode(new Uint8Array(this.view.buffer, this.view.byteOffset + this.offset, len));
    this.offset += len;
    return s;
  }
}

export class Writer {
  private buf: Uint8Array;
  private len = 0;

  constructor(capacity = 16) {
    this.buf = new Uint8Array(capacity);
  }

  private ensure(n: number) {
    if (this.len + n <= this.buf.length) return;
    const next = new Uint8Array(Math.max(this.buf.length * 2, this.len + n));
    next.set(this.buf.subarray(0, this.len));
    this.buf = next;
  }

  public u8(v: number): this {
    this.ensure(1);
    this.buf[this.len++] = v & 0xff;
    return this;
  }

  public u16(v: number): this {
    this.ensure(2);
    this.buf[this.len++] = v & 0xff;
    this.buf[this.len++] = (v >>> 8) & 0xff;
    return this;
  }

  public varU32(v: number): this {
    v >>>= 0;
    this.ensure(5);
    while (v >= 0x80) {
      this.buf[this.len++] = (v & 0x7f) | 0x80;
      v >>>= 7;
    }
    this.buf[this.len++] = v;
    return this;
  }

  public varI32(v: number): this {
    return this.varU32(zigzag(v | 0));
  }

  public str8(s: string): this {
    let bytes = textEncoder.encode(s);
    while (bytes.length > 255) {
      s = s.slice(0, -1);
      bytes = textEncoder.encode(s);
    }
    this.u8(bytes.length);
    this.ensure(bytes.length);
    this.buf.set(bytes, this.len);
    this.len += bytes.length;
    return this;
  }

  public bytes(): Bytes {
    return this.buf.slice(0, this.len);
  }
}
