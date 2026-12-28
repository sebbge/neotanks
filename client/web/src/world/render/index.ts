import type {Protocol} from '@/controller/Protocol';

import {Deferred, Err} from '@/types/result';
import {Rect} from '@/types';

import {type Entities, Tank, Shape} from '@/world/entity';

import {XPBar, Leaderboard, GameStats, Minimap, LeaderArrow, Vignette} from '@/ui';

import {Canvas} from './canvas';
import {Player} from '@/player';
import {teamColor} from '@/world/palette';
import {Theme} from '@/theme';

const FX_GROWTH = 0.5;
const BASE_ALPHA = 0.12;
const FX_TANK_REACH = 4;
const LIGHT_FADE = 3;
const GLOW_REACH = 0.7;
const SHADE_REACH = 1.1;
const SHADE_START = 0.35;

export class Renderer {
  private entities: Entities;
  public canvas: Canvas;

  public defs = new Deferred<Protocol.Defs>(null, Err.Render.NoRenderRefs);
  private defsById = new Map<number, Protocol.TankDef>();
  private gridSize: number = 112;
  public bases: Protocol.Packet.Input.Base[] = [];
  public mode = '';
  public regenDelay = 0;
  private xpTable: number[] = [];
  public tickRate = 25;
  private fps = 60;
  private layer = document.createElement('canvas');
  private lit = 0;
  private litAt = {x: 0, y: 0};

  private xpBar: XPBar;
  private leaderboard: Leaderboard;
  private gameStats: GameStats;
  private minimap: Minimap;
  private leaderArrow = new LeaderArrow();
  private vignette = new Vignette();

  private readonly DEBUG_MODE: boolean = false; //DEBUG

  public updateDefs(defs: Protocol.Defs) {
    this.defs.set(defs);
    this.defsById = new Map(defs.tanks.map((d) => [d.mId, d]));
  }

  public defOf(mid: number): Protocol.TankDef | undefined {
    return this.defsById.get(mid);
  }

  public setXpTable(table: number[]) {
    this.xpTable = table;
    this.xpBar.setTable(table);
  }

  constructor(entities: Entities, canvas: HTMLCanvasElement, defs: Protocol.Defs) {
    this.entities = entities;
    this.canvas = new Canvas(canvas);
    this.updateDefs(defs);
    this.xpBar = new XPBar(0);
    this.leaderboard = new Leaderboard();
    this.gameStats = new GameStats();
    this.minimap = new Minimap();
  }

  public clear() {
    this.canvas.clear();
  }

  public grid(): void {
    const ctx = this.canvas.getCtx();
    const bounds = this.canvas.camera.getBounds();
    let canvasD = this.canvas.getDimensions();

    // default:  '#cdcdcd';
    // blueish: '#c4c4cd'
    // redish:  '#cdc4c4'
    const palette = Theme.palette;
    ctx.fillStyle = palette.background;
    ctx.fillRect(0, 0, canvasD.width, canvasD.height);

    const gridAlpha = Math.min(1, this.canvas.camera.getScale() * palette.gridAlpha);
    ctx.strokeStyle = `rgba(${palette.grid}, ${gridAlpha})`;
    ctx.lineWidth = 1;

    const startX = Math.floor(bounds.left / this.gridSize) * this.gridSize;
    const startY = Math.floor(bounds.top / this.gridSize) * this.gridSize;

    for (let x = startX; x <= bounds.right; x += this.gridSize) {
      const screen = this.canvas.camera.worldToScreen({x, y: 0});
      ctx.beginPath();
      ctx.moveTo(screen.x, 0);
      ctx.lineTo(screen.x, canvasD.height);
      ctx.stroke();
    }

    for (let y = startY; y <= bounds.bottom; y += this.gridSize) {
      const screen = this.canvas.camera.worldToScreen({x: 0, y});
      ctx.beginPath();
      ctx.moveTo(0, screen.y);
      ctx.lineTo(canvasD.width, screen.y);
      ctx.stroke();
    }
  }

  public worldBounds(bounds: Rect) {
    const ctx = this.canvas.getCtx();
    const topLeft = this.canvas.camera.worldToScreen(bounds.min);
    const bottomRight = this.canvas.camera.worldToScreen(bounds.max);

    const canvasD = this.canvas.getDimensions();

    ctx.fillStyle = Theme.palette.outside;
    ctx.fillRect(0, 0, canvasD.width, Math.max(0, topLeft.y));
    ctx.fillRect(0, bottomRight.y, canvasD.width, canvasD.height - bottomRight.y);
    ctx.fillRect(0, topLeft.y, Math.max(0, topLeft.x), bottomRight.y - topLeft.y);
    ctx.fillRect(bottomRight.x, topLeft.y, canvasD.width - bottomRight.x, bottomRight.y - topLeft.y);
  }

  private teamBases() {
    const ctx = this.canvas.getCtx();
    for (const base of this.bases) {
      const min = this.canvas.camera.worldToScreen(base.area.min);
      const max = this.canvas.camera.worldToScreen(base.area.max);
      ctx.save();
      ctx.globalAlpha = BASE_ALPHA;
      ctx.fillStyle = teamColor(base.team);
      ctx.fillRect(min.x, min.y, max.x - min.x, max.y - min.y);
      ctx.restore();
    }
  }

  private aimLine(tank: Tank | null) {
    if (!tank || !this.canvas.hud.touch) return;
    const ctx = this.canvas.getCtx();
    const {width, height} = this.canvas.getDimensions();
    const {grid, gridAlpha} = Theme.palette;
    const {x, y} = this.canvas.camera.worldToScreen(tank.pos);
    const reach = Math.hypot(width, height);

    ctx.strokeStyle = `rgba(${grid}, ${gridAlpha})`;
    ctx.lineWidth = this.canvas.camera.lineWidth(5);
    ctx.beginPath();
    ctx.moveTo(x, y);
    ctx.lineTo(x + Math.cos(tank.angle) * reach, y + Math.sin(tank.angle) * reach);
    ctx.stroke();
  }

  public entity(bounds: Rect | null, renderTick: number, dt: number): void {
    const ctx = this.canvas.getCtx();

    for (const shape of this.entities.shapes.values()) {
      shape.render(this.canvas, bounds, renderTick, dt);
      if (this.DEBUG_MODE) {
        this.debug__showHitbox(ctx, shape);
      }
    }
    for (const bullet of this.entities.bullets.values()) {
      bullet.render(this.canvas, renderTick, dt);
      if (this.DEBUG_MODE) {
        this.debug__showHitbox(ctx, bullet);
      }
    }
    for (const tank of this.entities.tanks.values()) {
      this.renderTank(tank, dt);
      if (this.DEBUG_MODE) {
        this.debug__showHitbox(ctx, tank);
      }
    }
  }

  private renderTank(tank: Tank, dt: number) {
    const tankDef = this.defsById.get(tank.kindId);
    if (tankDef) tank.render(this.canvas, tankDef, dt);
    else console.warn('No tank def');
  }

  private debug__showHitbox(ctx: CanvasRenderingContext2D, entity: {pos: {x: number; y: number}; radius: number}) {
    const screen = this.canvas.camera.worldToScreen(entity.pos);
    const screenRadius = entity.radius * this.canvas.camera.getScale();

    ctx.save();
    ctx.beginPath();
    ctx.arc(screen.x, screen.y, screenRadius, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(0, 255, 0, 0.6)';
    ctx.fill();
    ctx.restore();
  }

  public deathEffects(): void {
    const ctx = this.canvas.getCtx();
    const camera = this.canvas.camera;

    for (const effect of this.entities.deathFX.values()) {
      const e = effect.entity;
      const progress = Math.min(1, effect.lifetime / effect.maxLifetime);
      const screen = camera.worldToScreen(e.pos);
      const radius = e.radius * camera.getScale() * (1 + progress * FX_GROWTH);
      const alpha = 1 - progress;

      if (e instanceof Tank) {
        const def = this.defsById.get(e.kindId);
        if (def) this.fadeTank(e, def, screen.x, screen.y, radius, alpha);
        continue;
      }

      ctx.save();
      ctx.globalAlpha = alpha;
      if (e instanceof Shape) e.paint(this.canvas, screen.x, screen.y, radius, e.color);
      else e.paint(this.canvas, screen.x, screen.y, radius);
      ctx.restore();
    }
  }

  private fadeTank(tank: Tank, def: Protocol.TankDef, x: number, y: number, radius: number, alpha: number) {
    const {width, height} = this.canvas.getDimensions();
    if (this.layer.width !== width || this.layer.height !== height) {
      this.layer.width = width;
      this.layer.height = height;
    }
    const layer = this.layer.getContext('2d');
    if (!layer) return;

    const reach = radius * FX_TANK_REACH;
    const left = Math.max(0, Math.floor(x - reach));
    const top = Math.max(0, Math.floor(y - reach));
    const w = Math.min(width, Math.ceil(x + reach)) - left;
    const h = Math.min(height, Math.ceil(y + reach)) - top;
    if (w <= 0 || h <= 0) return;

    layer.clearRect(left, top, w, h);
    layer.lineWidth = this.canvas.camera.lineWidth();
    layer.lineJoin = 'round';
    layer.lineCap = 'round';
    Tank.draw(
      layer,
      def,
      x,
      y,
      radius,
      tank.angle,
      tank.color,
      undefined,
      (c) => this.canvas.edge(c),
      (c) => this.canvas.tone(c),
      tank.turrets
    );

    const ctx = this.canvas.getCtx();
    ctx.save();
    ctx.globalAlpha = alpha;
    ctx.drawImage(this.layer, left, top, w, h, left, top, w, h);
    ctx.restore();
  }

  private debug__showFov(player: Player): void {
    const tank = player.getTank();
    if (!tank) return;

    const SERVER_BASE_W = 1920;
    const SERVER_BASE_H = 1080;
    const fov = tank.fov;

    const halfW = SERVER_BASE_W / fov / 1.5;
    const halfH = SERVER_BASE_H / fov / 1.5;

    const fovLeft = tank.pos.x - halfW;
    const fovRight = tank.pos.x + halfW;
    const fovTop = tank.pos.y - halfH;
    const fovBottom = tank.pos.y + halfH;

    const topLeft = this.canvas.camera.worldToScreen({x: fovLeft, y: fovTop});
    const bottomRight = this.canvas.camera.worldToScreen({x: fovRight, y: fovBottom});

    const ctx = this.canvas.getCtx();
    const canvasD = this.canvas.getDimensions();

    ctx.save();
    ctx.fillStyle = 'rgba(255, 0, 0, 0.15)';

    ctx.fillRect(0, 0, canvasD.width, Math.max(0, topLeft.y));
    ctx.fillRect(0, bottomRight.y, canvasD.width, canvasD.height - bottomRight.y);
    ctx.fillRect(0, topLeft.y, Math.max(0, topLeft.x), bottomRight.y - topLeft.y);
    ctx.fillRect(bottomRight.x, topLeft.y, canvasD.width - bottomRight.x, bottomRight.y - topLeft.y);

    ctx.strokeStyle = 'rgba(255, 0, 0, 0.5)';
    ctx.lineWidth = 2;
    ctx.strokeRect(topLeft.x, topLeft.y, bottomRight.x - topLeft.x, bottomRight.y - topLeft.y);

    ctx.restore();
  }

  private light(tank: Tank | null, dt: number) {
    if (tank) this.litAt = this.canvas.camera.worldToScreen(tank.pos);
    this.lit += ((tank ? 1 : 0) - this.lit) * Math.min(1, LIGHT_FADE * dt);
  }

  private glow() {
    const alpha = Theme.palette.glow * this.lit;
    if (alpha < 0.002) return;
    const ctx = this.canvas.getCtx();
    const {width, height} = this.canvas.getDimensions();
    const {x, y} = this.litAt;
    const reach = Math.hypot(width, height) * 0.5 * GLOW_REACH;

    const g = ctx.createRadialGradient(x, y, 0, x, y, reach);
    g.addColorStop(0, `rgba(255, 255, 255, ${alpha})`);
    g.addColorStop(0.45, `rgba(255, 255, 255, ${alpha * 0.5})`);
    g.addColorStop(1, 'rgba(255, 255, 255, 0)');
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, width, height);
  }

  private shade() {
    const alpha = Theme.palette.shade * this.lit;
    if (alpha < 0.002) return;
    const ctx = this.canvas.getCtx();
    const {width, height} = this.canvas.getDimensions();
    const {x, y} = this.litAt;
    const reach = Math.hypot(width, height) * 0.5 * SHADE_REACH;

    const g = ctx.createRadialGradient(x, y, 0, x, y, reach);
    g.addColorStop(0, 'rgba(10, 10, 20, 0)');
    g.addColorStop(SHADE_START, 'rgba(10, 10, 20, 0)');
    g.addColorStop(0.75, `rgba(10, 10, 20, ${alpha * 0.55})`);
    g.addColorStop(1, `rgba(10, 10, 20, ${alpha})`);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, width, height);
  }

  public render(
    player: Player,
    net: NetStats,
    bounds: Rect | null,
    leaderboard: Protocol.Packet.Input.Leaderboard | null,
    renderTick: number,
    dt: number
  ): void {
    for (const tank of this.entities.tanks.values()) tank.animate(renderTick, dt, bounds);

    this.clear();
    this.grid();
    if (bounds) this.worldBounds(bounds);
    this.teamBases();
    this.light(player.getTank(), dt);
    this.glow();
    this.aimLine(player.getTank());
    this.entity(bounds, renderTick, dt);
    this.deathEffects();
    this.shade();

    if (this.DEBUG_MODE) this.debug__showFov(player);
    //

    const localTank = player.getTank();
    this.vignette.render(this.canvas, localTank, dt);
    if (!localTank) return;
    this.leaderArrow.render(this.canvas, localTank, dt);
    this.xpBar.render(this.canvas, localTank, dt);

    const counts = {
      tanks: this.entities.tanks.size,
      bullets: this.entities.bullets.size,
      shapes: this.entities.shapes.size,
    };
    this.fps += ((dt > 0 ? 1 / dt : 0) - this.fps) * 0.1;

    const defOf = (mid: number) => this.defOf(mid);
    const def = this.defOf(localTank.kindId);
    this.gameStats.render(this.canvas, {
      net,
      counts,
      fps: this.fps,
      players: leaderboard?.players ?? 0,
      mode: this.mode,
      tank: localTank,
      def,
      speed: Math.hypot(localTank.track.velX(this.tickRate), localTank.track.velY(this.tickRate)),
      nextXp: this.xpTable[localTank.level] ?? null,
    });
    if (leaderboard) this.leaderboard.render(this.canvas, leaderboard.entries, player.getId() ?? -1, defOf, dt);
    if (bounds) {
      const shots = [...this.entities.bullets.values()].filter((b) => b.outline.own);
      this.minimap.render(this.canvas, localTank, def, bounds, this.bases, shots, this.regenDelay, dt);
    }
  }

  public toggleStats() {
    this.gameStats.toggle();
  }
}

export type {Canvas};

export interface NetStats {
  region: string;
  latency: number;
  avgPacketSize: number;
  bytesPerSec: number;
  tps: number;
}
export type {Camera} from './canvas';
