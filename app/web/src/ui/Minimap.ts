import type {Canvas} from '@/world/render';
import type {Rect} from '@/types';
import {Tank, type Bullet} from '@/world/entity';
import type {Protocol} from '@/controller/Protocol';
import {REGEN, healthColor, paintColor} from '@/world/palette';
import {Theme} from '@/theme';

const ICON_RADIUS = 4;
const SHOT_RADIUS = 2;
const FOOTER_H = 22;
const FOOTER_GAP = 4;
const FOOTER_OUTLINE = '#555';
const GLOW = 0.3;
const PULSE_SECS = 0.9;
const SMOOTHING = 10;

export class Minimap {
  private readonly size = 175;
  private readonly margin = 14;
  private readonly padding = 2;
  private readonly radius = 10;

  private clock = 0;
  private health = 1;
  private regenLeft = 0;

  public render(
    canvas: Canvas,
    tank: Tank,
    def: Protocol.TankDef | undefined,
    bounds: Rect,
    bases: Protocol.Packet.Input.Base[],
    shots: Bullet[],
    regenDelay: number,
    dt: number
  ): void {
    const ctx = canvas.getCtx();
    const dim = canvas.getDimensions();

    const mapSize = this.size - this.padding * 2;
    const height = this.padding + mapSize + FOOTER_GAP + FOOTER_H;
    const outerX = dim.width - this.size - this.margin;
    const outerY = dim.height - height - this.margin;

    ctx.save();

    // bg
    ctx.fillStyle = Theme.palette.minimap;
    canvas.roundRect(ctx, outerX, outerY, this.size, height, this.radius);
    ctx.fill();

    // border
    ctx.strokeStyle = '#555';
    ctx.lineWidth = 2.5;
    canvas.roundRect(ctx, outerX, outerY, this.size, height, this.radius);
    ctx.stroke();

    const mapX = outerX + this.padding;
    const mapY = outerY + this.padding;
    const footerTop = mapY + mapSize + FOOTER_GAP / 2;
    ctx.save();
    canvas.roundRect(ctx, outerX, outerY, this.size, height, this.radius);
    ctx.clip();
    ctx.fillStyle = FOOTER_OUTLINE;
    ctx.fillRect(outerX, footerTop, this.size, outerY + height - footerTop);
    const pieceTop = mapY + mapSize + FOOTER_GAP;
    this.footer(canvas, tank, regenDelay, dt, outerX, pieceTop, this.size, outerY + height - pieceTop);
    ctx.restore();

    ctx.strokeStyle = '#555';
    ctx.lineWidth = 2.5;
    canvas.roundRect(ctx, outerX, outerY, this.size, height, this.radius);
    ctx.stroke();

    const worldW = bounds.max.x - bounds.min.x;
    const worldH = bounds.max.y - bounds.min.y;
    const toMapX = (wx: number) => mapX + ((wx - bounds.min.x) / worldW) * mapSize;
    const toMapY = (wy: number) => mapY + ((wy - bounds.min.y) / worldH) * mapSize;

    ctx.save();
    ctx.globalAlpha = 0.3;
    for (const base of bases) {
      ctx.fillStyle = paintColor({kind: 'team', team: base.team});
      const x = toMapX(base.area.min.x);
      const y = toMapY(base.area.min.y);
      ctx.fillRect(x, y, toMapX(base.area.max.x) - x, toMapY(base.area.max.y) - y);
    }
    ctx.restore();

    const dot = (x: number, y: number) => {
      ctx.beginPath();
      ctx.arc(x, y, SHOT_RADIUS, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
    };
    ctx.fillStyle = tank.color;
    ctx.strokeStyle = canvas.darkenColor(tank.color);
    ctx.lineWidth = 1;
    for (const shot of shots) dot(toMapX(shot.pos.x), toMapY(shot.pos.y));
    for (const [x, y] of tank.radar) dot(mapX + x * mapSize, mapY + y * mapSize);

    if (def) {
      ctx.lineWidth = 1.2;
      ctx.lineJoin = 'round';
      Tank.draw(ctx, def, toMapX(tank.pos.x), toMapY(tank.pos.y), ICON_RADIUS, tank.angle, tank.color, undefined, (c) =>
        canvas.darkenColor(c)
      );
    }

    ctx.restore();
  }

  private footer(
    canvas: Canvas,
    tank: Tank,
    regenDelay: number,
    dt: number,
    x: number,
    y: number,
    w: number,
    h: number
  ) {
    const ctx = canvas.getCtx();
    const vitals = tank.vitals;
    const fraction = vitals ? vitals.hp / Math.max(1, vitals.maxHp) : 1;
    this.clock += dt;
    this.health += (fraction - this.health) * Math.min(1, SMOOTHING * dt);
    const serverLeft = vitals?.regenIn ?? 0;
    this.regenLeft = Math.abs(serverLeft - this.regenLeft) > 0.15 ? serverLeft : Math.max(0, this.regenLeft - dt);

    const side = h;
    const full = fraction >= 1;

    ctx.fillStyle = REGEN;
    if (!full && this.regenLeft > 0) {
      const progress = 1 - Math.min(1, this.regenLeft / Math.max(0.1, regenDelay));
      const cx = x + side / 2;
      const cy = y + side / 2;
      ctx.save();
      ctx.beginPath();
      ctx.rect(x, y, side, side);
      ctx.clip();
      ctx.beginPath();
      ctx.moveTo(cx, cy);
      ctx.arc(cx, cy, side, -Math.PI / 2, -Math.PI / 2 + Math.PI * 2 * progress);
      ctx.closePath();
      ctx.fill();
      ctx.restore();
    } else {
      ctx.fillRect(x, y, side, side);
    }

    const barX = x + side + FOOTER_GAP;
    const barW = x + w - barX;
    const regenerating = !full && this.regenLeft <= 0;
    const pulse = regenerating ? (Math.sin((this.clock / PULSE_SECS) * Math.PI * 2) + 1) / 2 : 0;
    ctx.fillStyle = canvas.blendTo(healthColor(this.health), '#ffffff', pulse * GLOW);
    ctx.fillRect(barX, y, barW * Math.max(0, Math.min(1, this.health)), h);
  }
}
