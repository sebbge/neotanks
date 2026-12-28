import type {Canvas} from '@/world/render';
import type {Tank} from '@/world/entity';
import type {Bars} from './Bars';
import type {Layout} from '.';
import {Minimap} from '@/ui/Minimap';
import {Theme} from '@/theme';

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;
const GOLD = '#FFD780';
const READY = {card: '#ffffff', star: GOLD, outline: '#000'};
const EMPTY = {card: '#555555', star: '#999', outline: '#333'};

const BUTTON = 64;
const BUTTON_GAP = 8;
const STAR = 20;

const COLS = 4;
const BAR = {w: 140, h: 46, radius: 14, text: 15};
const GAP = 8;
const PADDING = 16;
const HEADER_H = 48;
const BOTTOM = 30;
const WIDTH = COLS * (BAR.w + GAP) - GAP + PADDING * 2;
const RADIUS = 18;
const OPACITY = 0.5;
const CROSS = 8;
const CROSS_W = 72;
const SMOOTHING = 10;

export class Sheet implements Layout {
  private open = false;
  private progress = 0;

  constructor(private bars: Bars) {}

  public reset(): void {
    this.open = false;
    this.progress = 0;
  }

  public render(canvas: Canvas, tank: Tank, ids: number[], dt: number): void {
    const target = this.open ? 1 : 0;
    this.progress += (target - this.progress) * Math.min(1, SMOOTHING * dt);
    if (Math.abs(target - this.progress) < 0.002) this.progress = target;

    const ctx = canvas.getCtx();
    ctx.save();
    canvas.hud.begin();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';
    this.button(canvas, tank.statPoints);
    if (this.progress > 0) this.body(canvas, tank, ids);
    ctx.restore();
  }

  private button(canvas: Canvas, points: number) {
    const ctx = canvas.getCtx();
    const map = Minimap.area(canvas.hud);
    const x = map.x;
    const y = map.y + map.h + BUTTON_GAP;
    const {card, star, outline} = points > 0 ? READY : EMPTY;

    canvas.hud.spot(x, y, BUTTON, BUTTON, () => (this.open = !this.open));
    canvas.card(ctx, x, y, BUTTON, card);
    Sheet.star(ctx, x + BUTTON / 2, y + BUTTON / 2, star, outline);
    if (points > 0) canvas.drawText(ctx, `x${points}`, x + BUTTON, y + 6, 21, 4, FONT, GOLD, '#000');
  }

  private static star(ctx: CanvasRenderingContext2D, x: number, y: number, color: string, outline: string) {
    ctx.save();
    ctx.translate(x, y);
    ctx.beginPath();
    for (let i = 0; i < 4; i++) {
      ctx.lineTo(0, -STAR);
      ctx.lineTo(STAR * 0.27, -STAR * 0.27);
      ctx.rotate(Math.PI / 2);
    }
    ctx.closePath();
    ctx.strokeStyle = outline;
    ctx.lineWidth = 5;
    ctx.stroke();
    ctx.fillStyle = color;
    ctx.fill();
    ctx.restore();
  }

  private body(canvas: Canvas, tank: Tank, ids: number[]) {
    const {hud} = canvas;
    const ctx = canvas.getCtx();
    const height = HEADER_H + Math.ceil(ids.length / COLS) * (BAR.h + GAP) - GAP + BOTTOM;
    const left = (hud.width - WIDTH) / 2;
    const top = hud.height - height * this.progress;
    const hasPoints = tank.statPoints > 0;

    if (this.open) {
      const close = () => (this.open = false);
      hud.spot(left, top, WIDTH, height, undefined, close);
      hud.spot(left + WIDTH - CROSS_W, top, CROSS_W, HEADER_H, close);
    }

    canvas.roundRect(ctx, left, top, WIDTH, height + RADIUS, RADIUS);
    ctx.globalAlpha = OPACITY;
    ctx.fillStyle = Theme.palette.minimap;
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.strokeStyle = '#555';
    ctx.lineWidth = 2.5;
    ctx.stroke();

    const middle = top + HEADER_H / 2;
    const label = `✦ ${tank.statPoints} points`;
    canvas.drawText(ctx, label, left + PADDING, middle, 18, 4, {...FONT, textAlign: 'left'}, GOLD, '#000');
    Sheet.cross(ctx, left + WIDTH - PADDING - CROSS, middle);

    ctx.globalAlpha = hasPoints ? 1 : 0.5;
    ids.forEach((id, index) => {
      const x = left + PADDING + (index % COLS) * (BAR.w + GAP);
      const y = top + HEADER_H + Math.floor(index / COLS) * (BAR.h + GAP);
      this.bars.draw(canvas, tank, id, x, y, BAR, this.open && hasPoints);
    });
  }

  private static cross(ctx: CanvasRenderingContext2D, x: number, y: number) {
    ctx.beginPath();
    ctx.moveTo(x - CROSS, y - CROSS);
    ctx.lineTo(x + CROSS, y + CROSS);
    ctx.moveTo(x + CROSS, y - CROSS);
    ctx.lineTo(x - CROSS, y + CROSS);
    ctx.strokeStyle = '#000';
    ctx.lineWidth = 8;
    ctx.stroke();
    ctx.strokeStyle = '#fff';
    ctx.lineWidth = 4;
    ctx.stroke();
  }
}
