import type {Controller} from '@/controller';
import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';
import type {Inputs} from '@/player';

import {Tank} from '@/world/entity';

const CARD_COLORS = ['#A8D4F7', '#F7A8B8', '#A8F7C9', '#F7E8A8', '#C9A8F7', '#F7B8A8', '#A8E8F7', '#B8A8F7'];

export class EvolutionUI {
  private size = 76;
  private gap = 8;
  private margin = 16;
  private radius = 10;
  private headerH = 24;

  private progress = 0;
  private animSmoothing = 10;
  private spin = 0;
  private spinSpeed = 1.2;

  private shown: number[] = [];
  private shownKey = '';
  private hoverAnim: number[] = [];
  private hovered = -1;
  private reachCache = new Map<number, number>();

  constructor(
    private controller: Controller,
    private inputs: Inputs
  ) {}

  public capturesPointer(): boolean {
    return this.hovered !== -1;
  }

  public render(canvas: Canvas, tank: Tank, defs: Protocol.Defs, dt: number) {
    canvas.getElement().style.cursor = 'crosshair';
    this.hovered = -1;

    const currentDef = defs.tanks.find((t) => t.mId === tank.kindId);
    const available = currentDef ? currentDef.to.filter((e) => tank.level >= e.level).map((e) => e.mId) : [];
    const key = available.join(',');

    if (key !== this.shownKey && (this.progress === 0 || this.shown.length === 0)) {
      this.shown = available;
      this.shownKey = key;
      this.hoverAnim = available.map(() => 0);
    }

    const active = key === this.shownKey && this.shown.length > 0;
    const target = active ? 1 : 0;
    this.progress += (target - this.progress) * Math.min(1, this.animSmoothing * dt);
    if (Math.abs(target - this.progress) < 0.002) this.progress = target;

    this.spin = (this.spin + this.spinSpeed * dt) % (Math.PI * 2);

    if (this.progress === 0 || this.shown.length === 0) return;

    const {size, gap} = this;
    const cols = Math.ceil(Math.sqrt(this.shown.length));
    const rows = Math.ceil(this.shown.length / cols);
    const gridW = cols * size + (cols - 1) * gap;
    const gridH = rows * size + (rows - 1) * gap;

    const {height} = canvas.getDimensions();
    const startX = this.margin - (1 - this.progress) * (this.margin + gridW + 24);
    const startY = height / 2 - (gridH + this.headerH) / 2 + this.headerH;
    const interactive = active && this.progress > 0.9;

    const ctx = canvas.getCtx();
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);

    canvas.drawText(
      ctx,
      'Evolve',
      startX + 2,
      startY - this.headerH / 2,
      16,
      4,
      {fontFamily: 'Fredoka, Arial', fontWeight: 'bold', textAlign: 'left'},
      '#FFD780',
      '#000'
    );

    const mx = this.inputs.mousePos.x;
    const my = this.inputs.mousePos.y;
    const hoverSmoothing = Math.min(1, 14 * dt);

    this.shown.forEach((mId, index) => {
      const evoDef = defs.tanks.find((t) => t.mId === mId);
      if (!evoDef) return;

      const x = startX + (index % cols) * (size + gap);
      const y = startY + Math.floor(index / cols) * (size + gap);

      const hover = interactive && mx >= x && mx <= x + size && my >= y && my <= y + size;
      if (hover) {
        this.hovered = index;
        canvas.getElement().style.cursor = 'pointer';
        if (this.inputs.leftClick) {
          this.controller.evolve(mId);
          this.inputs.leftClick = false;
        }
      }

      const h = (this.hoverAnim[index] ?? 0) + ((hover ? 1 : 0) - (this.hoverAnim[index] ?? 0)) * hoverSmoothing;
      this.hoverAnim[index] = h;

      const baseColor = CARD_COLORS[index % CARD_COLORS.length]!;
      const color = canvas.blendTo(baseColor, '#ffffff', h * 0.3);
      const scale = 1 + h * 0.06;
      const cx = x + size / 2;
      const cy = y + size / 2;

      ctx.save();
      ctx.translate(cx, cy);
      ctx.scale(scale, scale);

      const half = size / 2;
      canvas.roundRect(ctx, -half, -half, size, size, this.radius);
      ctx.fillStyle = color;
      ctx.fill();

      ctx.save();
      canvas.roundRect(ctx, -half, -half, size, size, this.radius);
      ctx.clip();
      ctx.fillStyle = 'rgba(255, 255, 255, 0.2)';
      ctx.fillRect(-half, -half, size, size * 0.45);
      ctx.restore();

      ctx.strokeStyle = canvas.darkenColor(baseColor, 0.6);
      ctx.lineWidth = 3;
      canvas.roundRect(ctx, -half, -half, size, size, this.radius);
      ctx.stroke();

      const tankRadius = Math.min(size * 0.24, (half - 8) / this.getReach(evoDef));
      ctx.lineWidth = 2;
      ctx.lineJoin = 'round';
      ctx.lineCap = 'round';
      Tank.draw(ctx, evoDef, 0, 0, tankRadius, this.spin, tank.color, undefined, (c) => canvas.darkenColor(c));

      ctx.restore();
    });

    ctx.restore();
  }

  private getReach(def: Protocol.TankDef): number {
    const cached = this.reachCache.get(def.mId);
    if (cached !== undefined) return cached;

    let reach = 1;
    const extend = (origin: {x: number; y: number}, poly: Protocol.IPoly) => {
      const polyScale = poly.radius / def.bbox.radius;
      for (const v of poly.vertices) {
        reach = Math.max(reach, Math.hypot(origin.x + v.x * polyScale, origin.y + v.y * polyScale));
      }
    };
    for (const c of def.cannons) {
      const mount = c.turret === null ? null : def.turrets[c.turret]?.offset;
      const dist = mount ? {x: c.dist.x + Math.hypot(mount.x, mount.y), y: c.dist.y} : c.dist;
      extend(dist, c.bbox);
      for (const p of c.parts) extend({x: dist.x + p.offset.x, y: dist.y + p.offset.y}, p.bbox);
    }

    this.reachCache.set(def.mId, reach);
    return reach;
  }
}
