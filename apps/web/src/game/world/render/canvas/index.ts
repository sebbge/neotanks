import {Camera} from './camera';
export class Canvas {
  private canvas: HTMLCanvasElement;
  public camera: Camera;
  private ctx: CanvasRenderingContext2D;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.camera = new Camera(this.canvas);
    this.ctx = canvas.getContext('2d')!;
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
  }

  public darkenColor(hex: string, amount: number = 0.125): string {
    const num = parseInt(hex.replace('#', ''), 16);
    const r = Math.max(0, (num >> 16) - Math.floor(255 * amount));
    const g = Math.max(0, ((num >> 8) & 0xff) - Math.floor(255 * amount));
    const b = Math.max(0, (num & 0xff) - Math.floor(255 * amount));
    return `#${((r << 16) | (g << 8) | b).toString(16).padStart(6, '0')}`;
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
