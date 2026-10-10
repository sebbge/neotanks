import type {Protocol} from '@/controller/Protocol';

import {Deferred, Err} from '@/types/result';
import {Rect} from '@/types';

import {type Entities, Tank} from '@/world/entity';

import {XPBar, Leaderboard, DeathScreen, GameStats, Minimap} from '@/ui';

import {Canvas} from './canvas';
import {Player} from '@/player';

export class Renderer {
  private entities: Entities;
  public canvas: Canvas;

  public defs = new Deferred<Protocol.Defs>(null, Err.Render.NoRenderRefs);
  private defsById = new Map<number, Protocol.TankDef>();
  private gridSize: number = 112;

  private xpBar: XPBar;
  private leaderboard: Leaderboard;
  private deathScreen: DeathScreen;
  private gameStats: GameStats;
  private minimap: Minimap;

  private readonly DEBUG_MODE: boolean = false; //DEBUG
  private readonly DEBUG_DARKTHEME: boolean = false; //DEBUG

  public updateDefs(defs: Protocol.Defs) {
    this.defs.set(defs);
    this.defsById = new Map(defs.tanks.map((d) => [d.mId, d]));
  }

  public setXpTable(table: number[]) {
    this.xpBar.setTable(table);
  }

  constructor(entities: Entities, canvas: HTMLCanvasElement, defs: Protocol.Defs) {
    this.entities = entities;
    this.canvas = new Canvas(canvas);
    this.updateDefs(defs);
    this.xpBar = new XPBar(0);
    this.leaderboard = new Leaderboard();
    this.deathScreen = new DeathScreen();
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
    if (this.DEBUG_DARKTHEME) ctx.fillStyle = '#36363b';
    else ctx.fillStyle = '#c4c4cd'; //
    //ctx.fillStyle = '#cdcdcd';
    ctx.fillRect(0, 0, canvasD.width, canvasD.height);

    const gridAlpha = Math.min(1, this.canvas.camera.getScale() * 0.2);
    if (this.DEBUG_DARKTHEME) ctx.strokeStyle = `rgba(255, 255, 255, ${gridAlpha})`;
    else ctx.strokeStyle = `rgba(0, 0, 0, ${gridAlpha})`;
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

    ctx.fillStyle = 'rgba(0, 0, 0, 0.2)';
    ctx.fillRect(0, 0, canvasD.width, Math.max(0, topLeft.y));
    ctx.fillRect(0, bottomRight.y, canvasD.width, canvasD.height - bottomRight.y);
    ctx.fillRect(0, topLeft.y, Math.max(0, topLeft.x), bottomRight.y - topLeft.y);
    ctx.fillRect(bottomRight.x, topLeft.y, canvasD.width - bottomRight.x, bottomRight.y - topLeft.y);
  }

  public entity(bounds: Rect | null, renderTick: number, dt: number): void {
    const ctx = this.canvas.getCtx();

    for (const shape of this.entities.shapes.values()) {
      shape.render(this.canvas, bounds, renderTick, dt, this.DEBUG_DARKTHEME);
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
      this.renderTank(tank, bounds, renderTick, dt);
      if (this.DEBUG_MODE) {
        this.debug__showHitbox(ctx, tank);
      }
    }
    for (const e of this.entities.dying) {
      if (e instanceof Tank) this.renderTank(e, bounds, renderTick, dt);
      else e.render(this.canvas, bounds, renderTick, dt, this.DEBUG_DARKTHEME);
    }
  }

  private renderTank(tank: Tank, bounds: Rect | null, renderTick: number, dt: number) {
    const tankDef = this.defsById.get(tank.kindId);
    if (tankDef) tank.render(this.canvas, tankDef, bounds, renderTick, dt);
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

    for (const [_id, effect] of this.entities.deathFX) {
      const screen = this.canvas.camera.worldToScreen(effect.pos);
      const screenRadius = effect.radius * this.canvas.camera.getScale() * effect.scale;
      const progress = effect.maxLifetime > 0 ? Math.max(0, Math.min(1, effect.lifetime / effect.maxLifetime)) : 1;

      ctx.save();
      ctx.globalAlpha = effect.alpha;
      ctx.translate(screen.x, screen.y);

      if (effect.type === 'bullet') {
        const drift = screenRadius * progress;
        ctx.translate(Math.cos(effect.angle) * drift, Math.sin(effect.angle) * drift);
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
      } else if (effect.type === 'shape') {
        ctx.rotate(effect.angle);
        ctx.beginPath();

        const sides = effect.sides || 3;
        if (sides === 4) ctx.rect(-screenRadius, -screenRadius, screenRadius * 2, screenRadius * 2);
        else {
          const visualRadius = screenRadius * Math.SQRT2;
          for (let i = 0; i < sides; i++) {
            const angle = (i * 2 * Math.PI) / sides - Math.PI / 2;
            const x = Math.cos(angle) * visualRadius;
            const y = Math.sin(angle) * visualRadius;
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.closePath();
        }

        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = this.canvas.darkenColor(effect.color);
        ctx.lineWidth = this.canvas.camera.lineWidth();
        ctx.stroke();
      } else if (effect.type === 'tank') {
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = this.canvas.darkenColor(effect.color);
        ctx.lineWidth = this.canvas.camera.lineWidth();
        ctx.stroke();
      }

      ctx.restore();
    }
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

  public render(
    player: Player,
    net: NetStats,
    bounds: Rect | null,
    leaderboard: Protocol.Packet.Input.Leaderboard | null,
    renderTick: number,
    dt: number
  ): void {
    this.clear();
    const ctx = this.canvas.getCtx();
    const canvasD = this.canvas.getDimensions();
    ctx.fillStyle = '#CDCDCD';
    ctx.fillRect(0, 0, canvasD.width, canvasD.height);

    this.grid();
    if (bounds) this.worldBounds(bounds);
    this.entity(bounds, renderTick, dt);
    this.deathEffects();

    if (this.DEBUG_MODE) this.debug__showFov(player);
    //

    const localTank = player.getTank();
    const localDeath = player.getDeath();
    if (localTank) {
      this.xpBar.render(this.canvas, localTank, dt);
    } else if (localDeath) {
      this.deathScreen.render(this.canvas, localDeath);
      return;
    } else return;

    const counts = {
      tanks: this.entities.tanks.size,
      bullets: this.entities.bullets.size,
      shapes: this.entities.shapes.size,
    };
    let fps = 60;
    fps += ((dt > 0 ? 1 / dt : 0) - fps) * 0.1;

    this.gameStats.render(this.canvas, net, counts, fps, leaderboard?.players ?? 0);
    if (leaderboard) this.leaderboard.render(this.canvas, leaderboard.entries, player.getId() ?? -1);
    if (localTank && bounds) this.minimap.render(this.canvas, localTank, bounds);
  }
}

export type {Canvas};

export interface NetStats {
  latency: number;
  avgPacketSize: number;
  bytesPerSec: number;
  tps: number;
}
export type {Camera} from './canvas';
