import {Vec2} from '@/types';
import type {Screen} from './screen';

const TOUCH_HEIGHT = 600;
const TOUCH_UNIT_MIN = 0.6;
const TOUCH_UNIT_MAX = 0.95;

interface Spot {
  x: number;
  y: number;
  w: number;
  h: number;
  press?: () => void;
  outside?: () => void;
}

export class Hud {
  public cursor: Vec2 | null = null;
  private spots: Spot[] = [];

  constructor(
    private canvas: HTMLCanvasElement,
    private ctx: CanvasRenderingContext2D,
    private screen: Screen
  ) {}

  public get touch(): boolean {
    return this.screen.touch;
  }

  public get scale(): number {
    const {width, height, density} = this.screen;
    if (!this.touch) return Math.max(1, this.screen.windowScale());
    const unit = Math.min(width, height) / density / TOUCH_HEIGHT;
    return density * Math.min(Math.max(unit, TOUCH_UNIT_MIN), TOUCH_UNIT_MAX);
  }

  public get width(): number {
    return this.screen.width / this.scale;
  }

  public get height(): number {
    return this.screen.height / this.scale;
  }

  public begin(): void {
    const {scale} = this;
    this.ctx.setTransform(scale, 0, 0, scale, 0, 0);
  }

  public from(pixel: Vec2): Vec2 {
    const {scale} = this;
    return new Vec2(pixel.x / scale, pixel.y / scale);
  }

  public at(clientX: number, clientY: number): Vec2 {
    return this.from(this.screen.at(clientX, clientY));
  }

  public clear(): void {
    this.spots.length = 0;
  }

  public spot(x: number, y: number, w: number, h: number, press?: () => void, outside?: () => void): boolean {
    const spot = {x, y, w, h, press, outside};
    this.spots.push(spot);
    const over = this.cursor !== null && Hud.inside(spot, this.cursor);
    if (over && press) this.canvas.style.cursor = 'pointer';
    return over;
  }

  public press(at: Vec2): boolean {
    const hit = this.spots.findLast((spot) => Hud.inside(spot, at));
    hit?.press?.();
    for (const spot of this.spots) if (!Hud.inside(spot, at)) spot.outside?.();
    return hit !== undefined;
  }

  private static inside(spot: Spot, at: Vec2): boolean {
    return at.x >= spot.x && at.x <= spot.x + spot.w && at.y >= spot.y && at.y <= spot.y + spot.h;
  }
}
