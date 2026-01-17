import type {Controller} from '@/controller';
import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';
import type {Inputs} from '@/player';

import {Tank} from '@/world/entity';
export class EvolutionUI {
  private size = 120;
  private gap = 10;
  private padding = 32;

  private offset = -100;
  private targetOffset = -100;
  private animSpeed = 250;

  constructor(
    private controller: Controller,
    private inputs: Inputs
  ) {}

  public render(canvas: Canvas, tank: Tank, defs: Protocol.Defs, dt: number) {
    canvas.getElement().style = 'cursor:crosshair;';
    let shouldShow = false;

    const currentDef = defs.tanks.find((t) => t.mId === tank.kindId);
    if (currentDef) {
      const availableCount = currentDef.to.filter((e) => tank.level >= e.level).length;
      if (availableCount > 0) shouldShow = true;
    }

    this.targetOffset = shouldShow ? 0 : -(this.size + this.padding * 2);
    if (Math.abs(this.offset - this.targetOffset) > 0.1) {
      const diff = this.targetOffset - this.offset;
      const step = this.animSpeed * dt;

      if (Math.abs(diff) < step) this.offset = this.targetOffset;
      else this.offset += Math.sign(diff) * step;
    }

    if (this.offset <= -(this.size + this.padding * 2)) return;

    if (!currentDef) return;
    const available = currentDef.to.filter((e) => tank.level >= e.level);
    if (available.length === 0 && shouldShow) return;

    const ctx = canvas.getCtx();
    const startX = this.padding + this.offset;
    const startY = this.padding;

    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);

    available.forEach((evo, index) => {
      const evoDef = defs.tanks.find((t) => t.mId === evo.mId);
      if (!evoDef) return;

      const x = startX;
      const y = startY + index * (this.size + this.gap);

      const mx = this.inputs.mousePos.x;
      const my = this.inputs.mousePos.y;
      const hover = mx >= x && mx <= x + this.size && my >= y && my <= y + this.size;

      if (hover) {
        canvas.getElement().style = 'cursor:pointer;';
        if (this.inputs.leftClick) {
          this.controller.evolve(evo.mId);
          this.inputs.leftClick = false;
        }
      }

      ctx.fillStyle = hover ? '#bdc3c7' : '#95a5a6';
      canvas.roundRect(ctx, x, y, this.size, this.size, 5);
      ctx.fill();

      ctx.strokeStyle = hover ? '#fff' : '#333';
      ctx.lineWidth = 2;
      ctx.stroke();

      const iconSize = this.size * 0.55;
      this.drawTankIcon(canvas, ctx, evoDef, x + this.size / 2, y + this.size / 2, iconSize / 2, tank.color);
    });

    ctx.restore();
  }

  private drawTankIcon(
    canvas: Canvas,
    ctx: CanvasRenderingContext2D,
    def: Protocol.TankDef,
    x: number,
    y: number,
    radius: number,
    color: string
  ) {
    ctx.lineWidth = 2;
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    const angle = -Math.PI / 4;
    const offset = this.getVisualOffset(def, radius, angle);

    Tank.draw(ctx, def, x - offset.x, y - offset.y, radius, angle, color, undefined, (c) => canvas.darkenColor(c));
  }

  private getVisualOffset(def: Protocol.TankDef, radius: number, angle: number): {x: number; y: number} {
    let minX = Infinity;
    let maxX = -Infinity;
    let minY = Infinity;
    let maxY = -Infinity;

    const addPoint = (x: number, y: number) => {
      if (x < minX) minX = x;
      if (x > maxX) maxX = x;
      if (y < minY) minY = y;
      if (y > maxY) maxY = y;
    };

    if (def.bbox.sides === 4) {
      const half = radius * 0.8;
      const pts = [
        {x: -half, y: -half},
        {x: half, y: -half},
        {x: half, y: half},
        {x: -half, y: half},
      ];
      for (const p of pts) {
        const rx = p.x * Math.cos(angle) - p.y * Math.sin(angle);
        const ry = p.x * Math.sin(angle) + p.y * Math.cos(angle);
        addPoint(rx, ry);
      }
    } else {
      addPoint(-radius, -radius);
      addPoint(radius, radius);
    }

    for (const c of def.cannons) {
      const polyRadius = c.bbox.radius * (radius / def.bbox.radius);
      const ang = angle + c.angleOffset;
      const cos = Math.cos(ang);
      const sin = Math.sin(ang);

      const dx = c.dist.x * radius;
      const dy = c.dist.y * radius;

      if (c.bbox.vertices.length > 0) {
        for (const v of c.bbox.vertices) {
          const vx = v.x * polyRadius + dx;
          const vy = v.y * polyRadius + dy;
          const wx = vx * cos - vy * sin;
          const wy = vx * sin + vy * cos;
          addPoint(wx, wy);
        }
      }
    }

    if (minX === Infinity) return {x: 0, y: 0};

    return {
      x: (minX + maxX) / 2,
      y: (minY + maxY) / 2,
    };
  }
}
