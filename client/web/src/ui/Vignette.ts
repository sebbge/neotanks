import type {Canvas} from '@/world/render';
import type {Tank} from '@/world/entity';
import {HEALTH_LOW_BELOW} from '@/world/palette';

const MAX_ALPHA = 0.25;
const FADE_SPEED = 3;
const INNER = 0.55;

export class Vignette {
  private alpha = 0;

  public render(canvas: Canvas, tank: Tank | null, dt: number): void {
    const vitals = tank?.vitals;
    const fraction = vitals ? vitals.hp / Math.max(1, vitals.maxHp) : 1;
    const target = fraction < HEALTH_LOW_BELOW ? 1 - (fraction / HEALTH_LOW_BELOW) * 0.4 : 0;
    this.alpha += (target - this.alpha) * Math.min(1, FADE_SPEED * dt);
    if (this.alpha < 0.005) return;

    const ctx = canvas.getCtx();
    const {width, height} = canvas.getDimensions();
    const x = width / 2;
    const y = height / 2;
    const reach = Math.hypot(width, height) / 2;
    const g = ctx.createRadialGradient(x, y, reach * INNER, x, y, reach);
    g.addColorStop(0, 'rgba(220, 30, 30, 0)');
    g.addColorStop(1, `rgba(220, 30, 30, ${this.alpha * MAX_ALPHA})`);

    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, width, height);
    ctx.restore();
  }
}
