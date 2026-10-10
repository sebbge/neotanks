import type {Canvas} from '@/world';

import {NetEntity} from './NetEntity';

export class Bullet extends NetEntity {
  constructor(
    slot: number,
    tick: number,
    public sides: number,
    public radius: number,
    public color: string
  ) {
    super(slot, tick);
  }

  public render(canvas: Canvas, renderTick: number, dt: number) {
    const ctx = canvas.getCtx();

    this.advance(renderTick, dt);

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();

    ctx.beginPath();
    ctx.arc(screen.x, screen.y, screenRadius, 0, Math.PI * 2);
    ctx.fillStyle = this.color;
    ctx.fill();
    ctx.strokeStyle = canvas.darkenColor(this.color);
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.stroke();
  }
}
