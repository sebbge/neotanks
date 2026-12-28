import type {Canvas} from '@/world/render';
import {Tank} from '@/world/entity';
import {Minimap} from './Minimap';

const TOUCH_GAP = 8;

type XPBarPhase = 'normal' | 'fill' | 'reset' | 'progress';
export class XPBar {
  public phase: XPBarPhase;
  public level: number;
  public percent: number;
  private xpPerLevel: number[] = [0];

  public setTable(table: number[]) {
    this.xpPerLevel = table.length ? table : [0];
  }

  constructor(percent: number) {
    this.phase = 'normal';
    this.level = 1;
    this.percent = percent;
  }

  public render(canvas: Canvas, tank: Tank, dt: number): void {
    const ctx = canvas.getCtx();
    const {width, height, touch} = canvas.hud;
    const map = Minimap.area(canvas.hud);
    const barWidth = touch ? map.w : 320;
    const barHeight = 22;
    const radius = barHeight / 2;

    const left = touch ? map.x : (width - barWidth) / 2;
    const centerX = left + barWidth / 2;
    const y = touch ? map.y - TOUCH_GAP - barHeight : height - 52;

    const xpCurrentLevel = this.xpPerLevel[tank.level - 1] ?? 0;
    const xpNextLevel = this.xpPerLevel[tank.level] ?? xpCurrentLevel;

    const span = xpNextLevel - xpCurrentLevel;
    const rawProgress = span > 0 ? (tank.xp - xpCurrentLevel) / span : 1;

    const targetPercent = Math.max(0, Math.min(1, rawProgress));

    if (tank.level !== this.level && this.phase === 'normal') {
      this.phase = 'fill';
    }

    const speed = 3 * dt;
    const smooth = 1 - Math.exp(-dt * 4);

    switch (this.phase) {
      case 'normal':
        this.percent += (targetPercent - this.percent) * smooth;
        break;

      case 'fill':
        this.percent += speed;
        if (this.percent >= 1) {
          this.percent = 1;
          this.level = tank.level;
          this.phase = 'reset';
        }
        break;

      case 'reset':
        this.percent -= speed;
        if (this.percent <= 0) {
          this.percent = 0;
          this.phase = 'progress';
        }
        break;

      case 'progress':
        this.percent += (targetPercent - this.percent) * smooth;
        if (Math.abs(this.percent - targetPercent) < 0.01) {
          this.phase = 'normal';
        }
        break;
    }

    const clamped = Math.max(0, Math.min(1, this.percent));

    ctx.save();
    canvas.hud.begin();

    ctx.save();
    canvas.roundRect(ctx, left - 1, y - 1, barWidth + 2, barHeight + 2, radius + 1);
    ctx.clip();

    ctx.fillStyle = '#555';
    ctx.fillRect(left - 2, y - 2, barWidth + 4, barHeight + 4);

    if (clamped > 0) {
      ctx.fillStyle = '#FFD780';
      ctx.fillRect(left, y, barWidth * clamped, barHeight);
    }

    ctx.restore();

    ctx.strokeStyle = '#444';
    ctx.lineWidth = 2.5;
    canvas.roundRect(ctx, left, y, barWidth, barHeight, radius);
    ctx.stroke();

    canvas.drawText(ctx, `Level ${this.level}`, centerX, y + barHeight / 2, 14, 3, {
      fontFamily: 'Fredoka, Arial',
    });
    ctx.restore();
  }
}
