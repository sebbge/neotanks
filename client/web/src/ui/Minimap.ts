import type {Canvas} from '@/world/render';
import type {Hud} from '@/world/render/canvas/hud';
import type {Rect} from '@/types';
import {Tank, type Bullet} from '@/world/entity';
import type {Protocol} from '@/controller/Protocol';
import {REGEN, healthColor, teamColor} from '@/world/palette';
import {Theme} from '@/theme';

const SIZE = 175;
const MARGIN = 14;
const TOUCH_TOP = 44;
const PADDING = 2;
const RADIUS = 10;
const MAP_SIZE = SIZE - PADDING * 2;
const ICON_RADIUS = 4;
const SHOT_RADIUS = 2;
const FOOTER_H = 22;
const FOOTER_GAP = 4;
const FOOTER_OUTLINE = '#555';
const HEIGHT = PADDING + MAP_SIZE + FOOTER_GAP + FOOTER_H;
const GLOW = 0.3;
const PULSE_SECS = 0.9;
const SMOOTHING = 10;

export class Minimap {
  private clock = 0;
  private health = 1;
  private regenLeft = 0;

  public static area({touch, width, height}: Hud): {x: number; y: number; w: number; h: number} {
    const x = touch ? MARGIN : width - SIZE - MARGIN;
    const y = touch ? TOUCH_TOP : height - HEIGHT - MARGIN;
    return {x, y, w: SIZE, h: HEIGHT};
  }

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
    const {hud} = canvas;

    const {x: outerX, y: outerY} = Minimap.area(hud);

    ctx.save();
    hud.begin();

    // bg
    ctx.fillStyle = Theme.palette.minimap;
    canvas.roundRect(ctx, outerX, outerY, SIZE, HEIGHT, RADIUS);
    ctx.fill();

    // border
    ctx.strokeStyle = '#555';
    ctx.lineWidth = 2.5;
    canvas.roundRect(ctx, outerX, outerY, SIZE, HEIGHT, RADIUS);
    ctx.stroke();

    const mapX = outerX + PADDING;
    const mapY = outerY + PADDING;
    const footerTop = mapY + MAP_SIZE + FOOTER_GAP / 2;
    ctx.save();
    canvas.roundRect(ctx, outerX, outerY, SIZE, HEIGHT, RADIUS);
    ctx.clip();
    ctx.fillStyle = FOOTER_OUTLINE;
    ctx.fillRect(outerX, footerTop, SIZE, outerY + HEIGHT - footerTop);
    const pieceTop = mapY + MAP_SIZE + FOOTER_GAP;
    this.footer(canvas, tank, regenDelay, dt, outerX, pieceTop, SIZE, outerY + HEIGHT - pieceTop);
    ctx.restore();

    ctx.strokeStyle = '#555';
    ctx.lineWidth = 2.5;
    canvas.roundRect(ctx, outerX, outerY, SIZE, HEIGHT, RADIUS);
    ctx.stroke();

    const worldW = bounds.max.x - bounds.min.x;
    const worldH = bounds.max.y - bounds.min.y;
    const toMapX = (wx: number) => mapX + ((wx - bounds.min.x) / worldW) * MAP_SIZE;
    const toMapY = (wy: number) => mapY + ((wy - bounds.min.y) / worldH) * MAP_SIZE;

    ctx.save();
    ctx.globalAlpha = 0.3;
    for (const base of bases) {
      ctx.fillStyle = teamColor(base.team);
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
    for (const [x, y] of tank.radar) dot(mapX + x * MAP_SIZE, mapY + y * MAP_SIZE);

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
