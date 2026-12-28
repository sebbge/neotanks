import {Camera} from './camera';
import {Hud} from './hud';
import {Screen} from './screen';
import {Theme} from '@/theme';
export class Canvas {
  private canvas: HTMLCanvasElement;
  public screen: Screen;
  public camera: Camera;
  public hud: Hud;
  private ctx: CanvasRenderingContext2D;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.screen = new Screen(this.canvas);
    this.camera = new Camera(this.screen);
    this.ctx = canvas.getContext('2d')!;
    this.hud = new Hud(this.canvas, this.ctx, this.screen);
    this.ctx.lineJoin = 'round';
    this.ctx.lineCap = 'round';
  }

  public getElement() {
    return this.canvas;
  }

  public getCtx() {
    return this.ctx;
  }

  public getDimensions(): {width: number; height: number} {
    return {width: this.canvas.width, height: this.canvas.height};
  }

  public clear() {
    this.ctx.setTransform(1, 0, 0, 1, 0, 0);
    this.ctx.globalAlpha = 1;
    this.ctx.globalCompositeOperation = 'source-over';
    this.ctx.clearRect(0, 0, this.canvas.width, this.canvas.height);
    this.hud.clear();
  }

  private darkCache = new Map<string, string>();

  public darkenColor(hex: string, intensity: number = 0.75) {
    const key = intensity === 0.75 ? hex : `${hex}|${intensity}`;
    let out = this.darkCache.get(key);
    if (out === undefined) {
      out = this.computeDarken(hex, intensity);
      if (this.darkCache.size > 4096) this.darkCache.clear();
      this.darkCache.set(key, out);
    }
    return out;
  }

  private toneCache = new Map<string, string>();

  public tone(hex: string) {
    const {tone, background} = Theme.palette;
    if (tone === 0) return hex;
    const key = `${background}|${hex}`;
    let out = this.toneCache.get(key);
    if (out === undefined) {
      out = this.blendTo(hex, background, tone);
      if (this.toneCache.size > 4096) this.toneCache.clear();
      this.toneCache.set(key, out);
    }
    return out;
  }

  public edge(hex: string) {
    return this.darkenColor(hex, Theme.palette.edge);
  }

  private computeDarken(hex: string, intensity: number) {
    hex = hex.replace(/^#/, '');
    if (hex.length === 3) {
      hex = hex
        .split('')
        .map((c) => c + c)
        .join('');
    }

    const r = parseInt(hex.slice(0, 2), 16);
    const g = parseInt(hex.slice(2, 4), 16);
    const b = parseInt(hex.slice(4, 6), 16);

    const toHex = (v: number) =>
      Math.floor(v * intensity)
        .toString(16)
        .padStart(2, '0');

    return `#${toHex(r)}${toHex(g)}${toHex(b)}`;
  }

  public blendTo(hex1: string, hex2: string, intensity: number): string {
    const num1 = parseInt(hex1.replace('#', ''), 16);
    const r1 = (num1 >> 16) & 0xff;
    const g1 = (num1 >> 8) & 0xff;
    const b1 = num1 & 0xff;

    const num2 = parseInt(hex2.replace('#', ''), 16);
    const r2 = (num2 >> 16) & 0xff;
    const g2 = (num2 >> 8) & 0xff;
    const b2 = num2 & 0xff;

    const newR = Math.round(r1 + (r2 - r1) * intensity);
    const newG = Math.round(g1 + (g2 - g1) * intensity);
    const newB = Math.round(b1 + (b2 - b1) * intensity);

    return `#${((newR << 16) | (newG << 8) | newB).toString(16).padStart(6, '0')}`;
  }

  public roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r);
    ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r);
    ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
  }

  public card(ctx: CanvasRenderingContext2D, x: number, y: number, size: number, color: string, lighten: number = 0) {
    this.roundRect(ctx, x, y, size, size, 10);
    ctx.fillStyle = this.blendTo(color, '#ffffff', lighten);
    ctx.fill();

    ctx.save();
    ctx.clip();
    ctx.fillStyle = 'rgba(255, 255, 255, 0.2)';
    ctx.fillRect(x, y, size, size * 0.45);
    ctx.restore();

    ctx.strokeStyle = this.darkenColor(color, 0.6);
    ctx.lineWidth = 3;
    ctx.stroke();
  }

  public drawText(
    ctx: CanvasRenderingContext2D,
    text: string,
    x: number,
    y: number,
    size: number = 12,
    outlineSize: number = 1,
    options?: {
      textAlign?: 'left' | 'center' | 'right';
      fontWeight?: 'normal' | 'bold';
      fontFamily?: string;
    },
    color: string = '#fff',
    outlineColor: string = '#222'
  ) {
    const {textAlign = 'center', fontWeight = 'bold', fontFamily = 'Arial'} = options || {};

    ctx.font = `${fontWeight} ${size}px ${fontFamily}`;
    ctx.textAlign = textAlign;
    ctx.textBaseline = 'middle';

    if (outlineSize > 0) {
      ctx.lineWidth = outlineSize;
      ctx.strokeStyle = outlineColor;
      ctx.strokeText(text, x, y);
    }

    ctx.fillStyle = color;
    ctx.fillText(text, x, y);
  }
}
export {Camera};
