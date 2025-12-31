export class Varint {
  static readU32(view: DataView, offset: number): {value: number; offset: number} {
    let result = 0;
    let shift = 0;

    for (let i = 0; i < 5; i++) {
      if (offset >= view.byteLength) throw new Error('Varint u32 out of bounds');
      const byte = view.getUint8(offset++);

      result |= (byte & 0x7f) << shift;
      if ((byte & 0x80) === 0) {
        return {value: result >>> 0, offset};
      }

      shift += 7;
    }

    throw new Error('Varint u32 too long');
  }

  static readU64(view: DataView, offset: number): {value: bigint; offset: number} {
    let result = 0n;
    let shift = 0n;

    for (let i = 0; i < 10; i++) {
      if (offset >= view.byteLength) throw new Error('Varint u64 out of bounds');
      const byte = BigInt(view.getUint8(offset++));

      result |= (byte & 0x7fn) << shift;
      if ((byte & 0x80n) === 0n) {
        return {value: result, offset};
      }

      shift += 7n;
    }

    throw new Error('Varint u64 too long');
  }

  static readI32(view: DataView, offset: number): {value: number; offset: number} {
    const uRes = this.readU32(view, offset);
    const u = uRes.value >>> 0;
    // zigzag decode: (u >> 1) ^ -(u & 1)
    const v = ((u >>> 1) ^ -(u & 1)) | 0;
    return {value: v, offset: uRes.offset};
  }
}
