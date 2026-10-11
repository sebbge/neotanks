export const POS_SCALE = 8;
export const RADIUS_SCALE = 8;
export const FOV_SCALE = 10000;
export const ANGLE_TO_RAD = (Math.PI * 2) / 65536;

export class Track {
  public p0 = 0;
  public p1 = 0;
  public v0 = 0;
  public v1 = 0;
  public a = 0;
  public w = 0;

  constructor(public base: number) {}

  public rebase(tick: number) {
    const dt = tick - this.base;
    this.p0 = (this.p0 + Math.imul(this.v0, dt)) | 0;
    this.p1 = (this.p1 + Math.imul(this.v1, dt)) | 0;
    this.a = (this.a + Math.imul(this.w, dt)) & 0xffff;
    this.base = tick;
  }

  public x(tick: number): number {
    return (this.p0 + this.v0 * (tick - this.base)) / POS_SCALE;
  }

  public y(tick: number): number {
    return (this.p1 + this.v1 * (tick - this.base)) / POS_SCALE;
  }

  public velX(rate: number): number {
    return (this.v0 / POS_SCALE) * rate;
  }

  public velY(rate: number): number {
    return (this.v1 / POS_SCALE) * rate;
  }

  public angle(tick: number): number {
    return (this.a + this.w * (tick - this.base)) * ANGLE_TO_RAD;
  }
}
