import type {Canvas} from '@/world/render';
import type {Tank} from '@/world/entity';
import type {Bars} from './Bars';
import type {Layout} from '.';

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;
const BAR = {w: 230, h: 20, radius: 10, text: 12};
const GAP = 6;
const MARGIN = 16;
const HEADER_H = 24;
const SPAN = MARGIN + BAR.w + 24;
const PEEK_ALPHA = 0.5;
const SMOOTHING = 10;

export class Panel implements Layout {
  private progress = 0;
  private alpha = 1;

  constructor(private bars: Bars) {}

  public render(canvas: Canvas, tank: Tank, ids: number[], dt: number): void {
    const {cursor, height} = canvas.hud;
    const top = height - MARGIN - ids.length * (BAR.h + GAP) + GAP;

    const hasPoints = tank.statPoints > 0;
    const near = cursor !== null && cursor.x <= SPAN && cursor.y >= top - HEADER_H - 16;

    const smoothing = Math.min(1, SMOOTHING * dt);
    const target = hasPoints || near ? 1 : 0;
    this.progress += (target - this.progress) * smoothing;
    if (Math.abs(target - this.progress) < 0.002) this.progress = target;
    this.alpha += ((hasPoints ? 1 : PEEK_ALPHA) - this.alpha) * smoothing;

    if (this.progress === 0) return;

    const ctx = canvas.getCtx();
    const left = MARGIN - (1 - this.progress) * SPAN;

    ctx.save();
    canvas.hud.begin();
    ctx.globalAlpha = this.alpha;

    if (hasPoints) {
      canvas.drawText(
        ctx,
        `✦ ${tank.statPoints} points`,
        left + 2,
        top - HEADER_H / 2,
        16,
        4,
        {...FONT, textAlign: 'left'},
        '#FFD780',
        '#000'
      );
    }

    ids.forEach((id, index) => {
      const y = top + index * (BAR.h + GAP);
      this.bars.draw(canvas, tank, id, left, y, BAR, hasPoints);
      canvas.drawText(
        ctx,
        `[${index + 1}]`,
        left + BAR.w - 8,
        y + BAR.h / 2 + 1,
        11,
        3,
        {...FONT, textAlign: 'right'},
        '#fff',
        '#000'
      );
    });

    ctx.restore();
  }
}
