import type {Protocol} from '@/controller/Protocol';
import type {Canvas, NetStats} from '@/world/render';
import type {Tank} from '@/world/entity';
import {TEAM_NAMES, healthColor} from '@/world/palette';
import {Theme} from '@/theme';

const GREEN = '#85E37D';
const ORANGE = '#FFB347';
const RED = '#F77D7D';

const FONT_SIZE = 16;
const OUTLINE = 1.5;
const LINE = 16;
const SECTION = 24;
const DOT_X = 12;
const TEXT_X = 24;
const OPTS = {textAlign: 'left' as const, fontWeight: 'normal' as const, fontFamily: 'Fredoka, monospace'};

function colorHigh(v: number, green: number, orange: number): string {
  if (v >= green) return GREEN;
  if (v >= orange) return ORANGE;
  return RED;
}

function colorLow(v: number, green: number, red: number): string {
  if (v <= green) return GREEN;
  if (v < red) return ORANGE;
  return RED;
}

function snakeCase(name: string): string {
  return name.replace(/([a-z0-9])([A-Z])/g, '$1_$2').toLowerCase();
}

export interface GameInfo {
  net: NetStats;
  counts: {tanks: number; bullets: number; shapes: number};
  fps: number;
  players: number;
  mode: string;
  tank: Tank;
  def: Protocol.TankDef | undefined;
  speed: number;
  nextXp: number | null;
}

export class GameStats {
  public visible = false;

  public toggle() {
    this.visible = !this.visible;
  }

  public render(canvas: Canvas, info: GameInfo): void {
    if (!this.visible) return;
    const ctx = canvas.getCtx();
    const {latency, avgPacketSize, bytesPerSec, tps} = info.net;
    const palette = Theme.palette;
    let y = 18;

    const line = (text: string, color?: string) => {
      if (color) this.dot(canvas, y, color);
      canvas.drawText(ctx, text, TEXT_X, y, FONT_SIZE, OUTLINE, OPTS, palette.statsText, palette.statsOutline);
      y += LINE;
    };
    const header = (text: string) => {
      y += SECTION - LINE;
      canvas.drawText(
        ctx,
        text,
        TEXT_X,
        y,
        FONT_SIZE + 1,
        OUTLINE,
        {...OPTS, fontWeight: 'bold'},
        palette.statsHeader,
        palette.statsHeaderOutline
      );
      y += 18;
    };

    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);

    line('Region: Local');
    line(`Mode: ${info.mode}`);
    line(`Players: ${info.players}`);

    header('I/O');
    line(`Client FPS: ${info.fps.toFixed(0)}`, colorHigh(info.fps, 50, 30));
    line(`Server TPS: ${tps}`, colorHigh(tps, 20, 14));
    line(`Avg. Ping: ${latency.toFixed(0)}ms`, colorLow(latency, 60, 120));
    line(`Avg. Packet: ~${avgPacketSize.toFixed(0)}B`, colorLow(avgPacketSize, 400, 600));
    line(`Bandwidth: ${(bytesPerSec / 1024).toFixed(1)} KB/s`, colorLow(bytesPerSec / 1024, 10, 15));

    header('Tank');
    const {tank} = info;
    const vitals = tank.vitals;
    line(`id: ${info.def ? snakeCase(info.def.name) : tank.kindId}`);
    if (tank.team !== null) line(`team: ${TEAM_NAMES[tank.team] ?? tank.team}`);
    if (vitals) {
      line(`hp: ${vitals.hp}/${vitals.maxHp}`, healthColor(vitals.hp / Math.max(1, vitals.maxHp)));
      line(
        `regen_in: ${vitals.hp >= vitals.maxHp ? 'full' : vitals.regenIn > 0 ? `${vitals.regenIn.toFixed(1)}s` : 'now'}`
      );
      if (vitals.shield > 0) line(`shield: ${vitals.shield.toFixed(1)}s`);
    }
    line(`xp: ${tank.xp}${info.nextXp === null ? ' (max)' : ` / ${info.nextXp}`}`);
    line(`kills: ${tank.kills}`);
    line(`speed: ${info.speed.toFixed(0)} u/s`);
    line(`pos: ${tank.pos.x.toFixed(0)}, ${tank.pos.y.toFixed(0)}`);

    header('FOV');
    line(`Scale: ${canvas.camera.getScale().toFixed(2)}`);
    line(`Tanks: ${info.counts.tanks}`);
    line(`Shapes: ${info.counts.shapes}`);
    line(`Bullets: ${info.counts.bullets}`);

    ctx.restore();
  }

  private dot(canvas: Canvas, y: number, color: string) {
    const ctx = canvas.getCtx();
    ctx.save();
    ctx.beginPath();
    ctx.arc(DOT_X, y, 4, 0, Math.PI * 2);
    ctx.fillStyle = color;
    ctx.fill();
    ctx.strokeStyle = canvas.darkenColor(color);
    ctx.lineWidth = 1.5;
    ctx.stroke();
    ctx.restore();
  }
}
