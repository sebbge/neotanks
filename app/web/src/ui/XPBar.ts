import type {Canvas} from '@/world/render';
import {Tank} from '@/world/entity';

// must be aligned with server XP_PER_LEVEL
const XP_PER_LEVEL = [
  0, 30, 91, 174, 276, 394, 527, 675, 836, 1009, 1194, 1391, 1599, 1817, 2046, 2285, 2533, 2792, 3059, 3335, 3621, 3914,
  4217, 4528, 4847, 5174, 5509, 5852, 6203, 6561, 6927, 7300, 7680, 8068, 8462, 8864, 9273, 9688, 10111, 10540, 10975,
  11418, 11866, 12322, 12783, 13251, 13726, 14206, 14693, 15186,
];

type XPBarPhase = 'normal' | 'fill' | 'reset' | 'progress';
export class XPBar {
  public phase: XPBarPhase;
  public level: number;
  public percent: number;

  constructor(percent: number) {
    this.phase = 'normal';
    this.level = 1;
    this.percent = percent;
  }

  public render(canvas: Canvas, tank: Tank, dt: number): void {
    const ctx = canvas.getCtx();
    const canvasD = canvas.getDimensions();
    const barWidth = 320;
    const barHeight = 22;
    const radius = barHeight / 2;

    const centerX = canvasD.width / 2;
    const left = centerX - barWidth / 2;
    const y = canvasD.height - 52;

    const xpCurrentLevel = XP_PER_LEVEL[tank.level - 1] ?? 0;
    const xpNextLevel = XP_PER_LEVEL[tank.level] ?? xpCurrentLevel;

    const rawProgress = (tank.xp - xpCurrentLevel) / (xpNextLevel - xpCurrentLevel);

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
  }
}
