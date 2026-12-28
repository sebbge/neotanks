import type {Canvas} from '@/world/render';
import type {Controller} from '@/controller';
import type {Tank} from '@/world/entity';
import {STAT_NAMES} from '@/types';

//TODO: palette
const STAT_COLORS = [
  '#F7A8B8', // Health Regen
  '#C9A8F7', // Max Health
  '#B8A8F7', // Body Damage
  '#A8D4F7', // Bullet Speed
  '#F7E8A8', // Bullet Penetration
  '#F7B8A8', // Bullet Damage
  '#A8F7C9', // Reload
  '#A8E8F7', // Movement Speed
];

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;
const DEFAULT_STAT_MAX = 7;
const SMOOTHING = 12;

export interface BarSize {
  w: number;
  h: number;
  radius: number;
  text: number;
}

export class Bars {
  private display: number[] = STAT_NAMES.map(() => 0);

  constructor(private controller: Controller) {}

  public animate(tank: Tank, ids: number[], dt: number): void {
    const smoothing = Math.min(1, SMOOTHING * dt);
    for (const id of ids) {
      const value = tank.stats[id]?.value ?? 0;
      this.display[id]! += (value - this.display[id]!) * smoothing;
    }
  }

  public draw(canvas: Canvas, tank: Tank, id: number, x: number, y: number, size: BarSize, active: boolean): void {
    const ctx = canvas.getCtx();
    const {w, h, radius, text} = size;
    const value = tank.stats[id]?.value ?? 0;
    const max = tank.stats[id]?.max ?? DEFAULT_STAT_MAX;
    const color = STAT_COLORS[id] ?? '#ddd';
    const segW = w / max;

    const upgradable = active && value < max;
    const upgrade = upgradable ? () => this.controller.upgradeStat(id) : undefined;
    const hover = active && canvas.hud.spot(x, y, w, h, upgrade);

    ctx.save();
    canvas.roundRect(ctx, x, y, w, h, radius);
    ctx.clip();

    ctx.fillStyle = '#555';
    ctx.fillRect(x, y, w, h);

    if (hover && upgradable) {
      ctx.save();
      ctx.fillStyle = color;
      ctx.globalAlpha *= 0.4;
      ctx.fillRect(x + value * segW, y, segW, h);
      ctx.restore();
    }

    const fillW = Math.max(0, Math.min(max, this.display[id]!)) * segW;
    if (fillW > 0) {
      ctx.fillStyle = color;
      ctx.fillRect(x, y, fillW, h);
    }

    ctx.strokeStyle = 'rgba(0, 0, 0, 0.25)';
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    for (let s = 1; s < max; s++) {
      ctx.moveTo(x + s * segW, y);
      ctx.lineTo(x + s * segW, y + h);
    }
    ctx.stroke();

    ctx.restore();

    ctx.strokeStyle = hover && upgradable ? '#eee' : '#444';
    ctx.lineWidth = 2.5;
    canvas.roundRect(ctx, x, y, w, h, radius);
    ctx.stroke();

    canvas.drawText(ctx, STAT_NAMES[id]!, x + w / 2, y + h / 2 + 1, text, 3, FONT, '#fff', '#000');
  }
}
