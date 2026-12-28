import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';
import {Tank} from '@/world/entity';
import {paintColor} from '@/world/palette';

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;
const MARGIN = 16;
const BAR_W = 200;
const BAR_H = 20;
const GAP = 6;
const TITLE_H = 28;
const ICON_W = 30;
const ICON_RADIUS = 7;
const ICON_ANGLE = -Math.PI / 4;
const BAR_BACKGROUND = '#555';
const BAR_OUTLINE = '#444';
const TOUCH_ROWS = 5;
const SMOOTHING = 8;
const FADE_SPEED = 4;

type Entry = Protocol.Packet.Input.LeaderEntry;

interface Row {
  entry: Entry;
  live: boolean;
  y: number;
  targetY: number;
  fill: number;
  targetFill: number;
  score: number;
  alpha: number;
}

function compact(score: number): string {
  if (score >= 1e6) return `${(score / 1e6).toFixed(2)}m`;
  if (score >= 1e3) return `${(score / 1e3).toFixed(1)}k`;
  return `${Math.round(score)}`;
}

export class Leaderboard {
  private rows = new Map<number, Row>();

  public render(
    canvas: Canvas,
    entries: Entry[],
    localPlayerId: number,
    defOf: (mid: number) => Protocol.TankDef | undefined,
    dt: number
  ): void {
    this.track(canvas.hud.touch ? entries.slice(0, TOUCH_ROWS) : entries);
    this.animate(dt);
    if (this.rows.size === 0) return;

    const ctx = canvas.getCtx();
    const {width} = canvas.hud;
    const barX = width - MARGIN - BAR_W;
    const iconX = barX - ICON_W / 2;
    const firstY = MARGIN + TITLE_H;

    ctx.save();
    canvas.hud.begin();
    canvas.drawText(ctx, 'Leaderboard', barX - ICON_W / 2 + (BAR_W + ICON_W) / 2, MARGIN + TITLE_H / 2, 20, 4, FONT);

    for (const row of this.rows.values()) {
      const {entry} = row;
      const y = firstY + row.y;
      const local = entry.id === localPlayerId;
      const color = local && entry.paint.kind === 'auto' ? paintColor({kind: 'own'}) : paintColor(entry.paint);

      ctx.save();
      ctx.globalAlpha = row.alpha;

      ctx.save();
      canvas.roundRect(ctx, barX, y, BAR_W, BAR_H, BAR_H / 2);
      ctx.clip();
      ctx.fillStyle = BAR_BACKGROUND;
      ctx.fillRect(barX, y, BAR_W, BAR_H);
      ctx.fillStyle = color;
      ctx.fillRect(barX, y, BAR_W * Math.max(0, Math.min(1, row.fill)), BAR_H);
      ctx.restore();

      ctx.strokeStyle = local ? '#eee' : BAR_OUTLINE;
      ctx.lineWidth = 2.5;
      canvas.roundRect(ctx, barX, y, BAR_W, BAR_H, BAR_H / 2);
      ctx.stroke();

      const textY = y + BAR_H / 2 + 1;
      const right = `${compact(row.score)} (${entry.level})`;
      canvas.drawText(ctx, entry.name || 'Tank', barX + 10, textY, 12, 3, {...FONT, textAlign: 'left'}, '#fff', '#000');
      canvas.drawText(ctx, right, barX + BAR_W - 8, textY, 11, 3, {...FONT, textAlign: 'right'}, '#fff', '#000');

      const def = defOf(entry.mid);
      if (def) {
        ctx.lineWidth = 1.5;
        ctx.lineJoin = 'round';
        Tank.draw(ctx, def, iconX, y + BAR_H / 2, ICON_RADIUS, ICON_ANGLE, color, undefined, (c) =>
          canvas.darkenColor(c)
        );
      }
      ctx.restore();
    }

    ctx.restore();
  }

  private track(entries: Entry[]) {
    for (const row of this.rows.values()) row.live = false;

    const top = entries[0]?.score ?? 0;
    const low = entries[entries.length - 1]?.score ?? 0;
    const span = top - low;

    entries.forEach((entry, i) => {
      const targetY = i * (BAR_H + GAP);
      const targetFill = span > 0 ? (entry.score - low) / span : 1;
      const row = this.rows.get(entry.id);
      if (row) {
        Object.assign(row, {entry, live: true, targetY, targetFill});
      } else {
        this.rows.set(entry.id, {
          entry,
          live: true,
          y: targetY,
          targetY,
          fill: 0,
          targetFill,
          score: entry.score,
          alpha: 0,
        });
      }
    });
  }

  private animate(dt: number) {
    const k = 1 - Math.exp(-SMOOTHING * dt);
    for (const [id, row] of this.rows) {
      row.y += (row.targetY - row.y) * k;
      row.fill += (row.targetFill - row.fill) * k;
      row.score += (row.entry.score - row.score) * k;
      row.alpha = Math.max(0, Math.min(1, row.alpha + (row.live ? 1 : -1) * FADE_SPEED * dt));
      if (!row.live && row.alpha === 0) this.rows.delete(id);
    }
  }
}
