const MAX_EXTRAPOLATION = 3;
const RESYNC_THRESHOLD = 3;
const DRIFT_SMOOTHING = 0.1;

export class NetClock {
  public rate = 25;
  private last = -1;
  private offset = 0;

  public reset() {
    this.last = -1;
  }

  public onSnapshot(tick16: number, now: number): number {
    let tick = tick16;
    if (this.last >= 0) {
      const delta = (tick16 - (this.last & 0xffff)) & 0xffff;
      tick = this.last + (delta < 0x8000 ? delta : delta - 0x10000);
    }

    const target = tick - (now / 1000) * this.rate;
    if (this.last < 0 || Math.abs(target - this.offset) > RESYNC_THRESHOLD) this.offset = target;
    else this.offset += (target - this.offset) * DRIFT_SMOOTHING;

    this.last = Math.max(this.last, tick);
    return tick;
  }

  public renderTick(now: number): number {
    if (this.last < 0) return 0;
    return Math.min((now / 1000) * this.rate + this.offset, this.last + MAX_EXTRAPOLATION);
  }
}
