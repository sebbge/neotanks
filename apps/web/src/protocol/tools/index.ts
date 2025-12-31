import {Varint} from './Varint';

const TAU = Math.PI * 2;

export class Decode {
  private static readonly POS_SCALE = 64;

  static posVi(view: DataView, offset: number): {value: number; offset: number} {
    const qRes = Varint.readI32(view, offset);
    return {value: qRes.value / Decode.POS_SCALE, offset: qRes.offset};
  }

  static angleU16(view: DataView, offset: number): {value: number; offset: number} {
    const q = view.getUint16(offset, true);
    const a = (q / 65535) * TAU - Math.PI;
    return {value: a, offset: offset + 2};
  }

  static colorU32(view: DataView, offset: number): {value: string; offset: number} {
    const colorU32 = view.getUint32(offset, true);
    const color = '#' + colorU32.toString(16).padStart(6, '0');
    return {value: color, offset: offset + 4};
  }
}

export class Encode {
  private static normalizePi(angle: number): number {
    let a = angle % TAU;
    if (a <= -Math.PI) a += TAU;
    else if (a > Math.PI) a -= TAU;
    return a;
  }

  static angleU16(angle: number): number {
    const a = Encode.normalizePi(angle);
    const t = (a + Math.PI) / TAU;
    const q = Math.round(t * 65535);
    return Math.max(0, Math.min(65535, q));
  }

  static moveInput = (v: number): number => (v < -0.5 ? 0b00 : v > 0.5 ? 0b10 : 0b01);
}

export {Varint};
