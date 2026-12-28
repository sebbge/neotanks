import type {Canvas} from '@/world/render';
import type {Controller} from '@/controller';
import type {Inputs} from '@/player';
import {Tank} from '@/world/entity';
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

const DEFAULT_STAT_MAX = 7;

export class StatPanel {
  private margin = 16;
  private barW = 230;
  private barH = 20;
  private gap = 6;
  private headerH = 24;

  private hiddenOffset = -(this.margin + this.barW + 24);
  private offset = this.hiddenOffset;
  private animSmoothing = 10;
  private alpha = 1;
  private peekAlpha = 0.5;

  private display: number[] = STAT_NAMES.map(() => 0);
  private hovered = -1;

  constructor(
    private controller: Controller,
    private inputs: Inputs
  ) {}

  public static available(tank: Tank): number[] {
    return STAT_NAMES.map((_, id) => id).filter((id) => tank.stats[id] !== undefined);
  }

  public capturesPointer(): boolean {
    return this.hovered !== -1;
  }

  public render(canvas: Canvas, tank: Tank, dt: number): void {
    const ids = StatPanel.available(tank);
    this.hovered = -1;
    if (ids.length === 0) return;

    const {height} = canvas.getDimensions();
    const {barW, barH, gap} = this;
    const firstBarY = height - this.margin - ids.length * (barH + gap) + gap;
    const mx = this.inputs.mousePos.x;
    const my = this.inputs.mousePos.y;

    const hasPoints = tank.statPoints > 0;
    const peek = !hasPoints && mx <= this.margin + barW + 24 && my >= firstBarY - this.headerH - 16;

    const smoothing = Math.min(1, this.animSmoothing * dt);
    const target = hasPoints || peek ? 0 : this.hiddenOffset;
    this.offset += (target - this.offset) * smoothing;
    if (Math.abs(target - this.offset) < 0.5) this.offset = target;
    this.alpha += ((hasPoints ? 1 : this.peekAlpha) - this.alpha) * smoothing;

    const fillSmoothing = Math.min(1, 12 * dt);
    for (const id of ids) {
      const value = tank.stats[id]?.value ?? 0;
      this.display[id]! += (value - this.display[id]!) * fillSmoothing;
    }

    if (this.offset <= this.hiddenOffset) return;

    const ctx = canvas.getCtx();
    const barX = this.margin + this.offset;
    const font = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold' as const};

    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.globalAlpha = this.alpha;

    if (hasPoints) {
      canvas.drawText(
        ctx,
        `✦ ${tank.statPoints} points`,
        barX + 2,
        firstBarY - this.headerH / 2,
        16,
        4,
        {...font, textAlign: 'left'},
        '#FFD780',
        '#000'
      );
    }

    ids.forEach((id, row) => {
      const barY = firstBarY + row * (barH + gap);
      const value = tank.stats[id]?.value ?? 0;
      const max = tank.stats[id]?.max ?? DEFAULT_STAT_MAX;
      const color = STAT_COLORS[id] ?? '#ddd';
      const segW = barW / max;

      const upgradable = hasPoints && value < max;
      const hover = hasPoints && mx >= barX && mx <= barX + barW && my >= barY && my <= barY + barH;
      if (hover) {
        this.hovered = id;
        if (upgradable) {
          canvas.getElement().style.cursor = 'pointer';
          if (this.inputs.leftClick) {
            this.controller.upgradeStat(id);
            this.inputs.leftClick = false;
          }
        }
      }

      ctx.save();
      canvas.roundRect(ctx, barX, barY, barW, barH, barH / 2);
      ctx.clip();

      ctx.fillStyle = '#555';
      ctx.fillRect(barX, barY, barW, barH);

      if (hover && upgradable) {
        ctx.fillStyle = color;
        ctx.globalAlpha = this.alpha * 0.4;
        ctx.fillRect(barX + value * segW, barY, segW, barH);
        ctx.globalAlpha = this.alpha;
      }

      const fillW = Math.max(0, Math.min(max, this.display[id]!)) * segW;
      if (fillW > 0) {
        ctx.fillStyle = color;
        ctx.fillRect(barX, barY, fillW, barH);
      }

      ctx.strokeStyle = 'rgba(0, 0, 0, 0.25)';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      for (let s = 1; s < max; s++) {
        ctx.moveTo(barX + s * segW, barY);
        ctx.lineTo(barX + s * segW, barY + barH);
      }
      ctx.stroke();

      ctx.restore();

      ctx.strokeStyle = hover && upgradable ? '#eee' : '#444';
      ctx.lineWidth = 2.5;
      canvas.roundRect(ctx, barX, barY, barW, barH, barH / 2);
      ctx.stroke();

      const textY = barY + barH / 2 + 1;
      canvas.drawText(ctx, STAT_NAMES[id]!, barX + barW / 2, textY, 12, 3, font, '#fff', '#000');
      canvas.drawText(
        ctx,
        `[${row + 1}]`,
        barX + barW - 8,
        textY,
        11,
        3,
        {...font, textAlign: 'right'},
        '#fff',
        '#000'
      );
    });

    ctx.restore();
  }
}
