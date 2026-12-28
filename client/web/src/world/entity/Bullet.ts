import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world';

import {NetEntity} from './NetEntity';
import {outline, shapeOutline} from './outline';

export class Bullet extends NetEntity {
  public angle = 0;

  constructor(
    slot: number,
    tick: number,
    public outline: Protocol.Outline,
    public radius: number,
    public color: string
  ) {
    super(slot, tick);
  }

  public render(canvas: Canvas, renderTick: number, dt: number) {
    this.advance(renderTick, dt);
    if (this.outline.sides >= 3) this.angle = this.track.angle(renderTick);
    const screen = canvas.camera.worldToScreen(this.pos);
    this.paint(canvas, screen.x, screen.y, this.radius * canvas.camera.getScale());
  }

  public paint(canvas: Canvas, x: number, y: number, radius: number) {
    const ctx = canvas.getCtx();
    const {sides, star, shaped} = this.outline;
    ctx.beginPath();
    if (sides >= 3 && shaped) shapeOutline(ctx, x, y, radius, sides, this.angle);
    else if (sides >= 3) outline(ctx, x, y, radius, sides, this.angle, star);
    else ctx.arc(x, y, radius, 0, Math.PI * 2);
    const fill = canvas.tone(this.color);
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.strokeStyle = canvas.edge(fill);
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.stroke();
  }
}
