import {Vec2} from '@/types';
import {Track} from './Track';

const MAX_CORRECTION = 200;
const CORRECTION_RATE = 12;

export abstract class NetEntity {
  public track: Track;
  public pos: Vec2 = new Vec2(0, 0);
  private offX = 0;
  private offY = 0;
  private visX = 0;
  private visY = 0;

  constructor(
    public slot: number,
    tick: number
  ) {
    this.track = new Track(tick);
  }

  public beginMotion(renderTick: number) {
    this.visX = this.track.x(renderTick) + this.offX;
    this.visY = this.track.y(renderTick) + this.offY;
  }

  public endMotion(renderTick: number, spawn: boolean) {
    const x = this.track.x(renderTick);
    const y = this.track.y(renderTick);
    let ox = spawn ? 0 : this.visX - x;
    let oy = spawn ? 0 : this.visY - y;
    if (Math.abs(ox) > MAX_CORRECTION || Math.abs(oy) > MAX_CORRECTION) ox = oy = 0;
    this.offX = ox;
    this.offY = oy;
    if (spawn) {
      this.pos.x = x;
      this.pos.y = y;
    }
  }

  protected advance(renderTick: number, dt: number) {
    const k = Math.exp(-CORRECTION_RATE * dt);
    this.offX *= k;
    this.offY *= k;
    this.pos.x = this.track.x(renderTick) + this.offX;
    this.pos.y = this.track.y(renderTick) + this.offY;
  }
}
