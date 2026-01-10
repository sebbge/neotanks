import type {MapN, Rect} from '@/types';
import {STAT_NAMES} from '@/types';

import type {Death} from '@/controller/protocol/input';
import type {Defs} from '@/controller/protocol';

import {Tank, Bullet, Shape, XPBar, type Entities} from '@/game/world/entity';

import {Canvas} from './canvas';
import {Camera} from './camera';
export class Renderer {
  public canvas: Canvas;
  public camera: Camera;

  public bounds!: Rect;
  private gridSize: number = 36;
  private defs: Defs;

  private xpBar: XPBar;

  constructor(canvas: HTMLCanvasElement, defs: Defs) {
    this.canvas = new Canvas(canvas);
    this.camera = new Camera(canvas);
    this.defs = defs;
    this.xpBar = new XPBar(0);
  }
  public updateDefs(defs: Defs) {
    this.defs = defs;
  }
  public updateBounds(bounds: Rect) {
    this.bounds = bounds;
  }

  public grid(): void {
    const ctx = this.canvas.getCtx();
    const bounds = this.camera.getBounds();

    ctx.strokeStyle = 'rgba(0, 0, 0, 0.1)';
    ctx.lineWidth = 1;

    const startX = Math.floor(bounds.left / this.gridSize) * this.gridSize;
    const startY = Math.floor(bounds.top / this.gridSize) * this.gridSize;

    let canvasD = this.canvas.getDimensions();

    for (let x = startX; x <= bounds.right; x += this.gridSize) {
      const screen = this.camera.worldToScreen({x, y: 0});
      ctx.beginPath();
      ctx.moveTo(screen.x, 0);
      ctx.lineTo(screen.x, canvasD.height);
      ctx.stroke();
    }

    for (let y = startY; y <= bounds.bottom; y += this.gridSize) {
      const screen = this.camera.worldToScreen({x: 0, y});
      ctx.beginPath();
      ctx.moveTo(0, screen.y);
      ctx.lineTo(canvasD.width, screen.y);
      ctx.stroke();
    }
  }

  public worldBounds(worldBounds: Rect): void {
    const ctx = this.canvas.getCtx();
    const topLeft = this.camera.worldToScreen(worldBounds.min);
    const bottomRight = this.camera.worldToScreen(worldBounds.max);

    const canvasD = this.canvas.getDimensions();

    ctx.fillStyle = 'rgba(0, 0, 0, 0.2)';
    ctx.fillRect(0, 0, canvasD.width, Math.max(0, topLeft.y));
    ctx.fillRect(0, bottomRight.y, canvasD.width, canvasD.height - bottomRight.y);
    ctx.fillRect(0, topLeft.y, Math.max(0, topLeft.x), bottomRight.y - topLeft.y);
    ctx.fillRect(bottomRight.x, topLeft.y, canvasD.width - bottomRight.x, bottomRight.y - topLeft.y);
  }

  // entities
  public tanks(tanks: MapN<Tank>, dt: number): void {
    for (const tank of tanks.values()) {
      const tankDef = this.defs.tanks.find((d) => d.mId === tank.kindId)!; //TODO:
      tank.render(this.canvas, this.camera, tankDef, dt);
    }
  }

  public bullets(bullets: MapN<Bullet>, dt: number): void {
    for (const bullet of bullets.values()) {
      bullet.render(this.canvas, this.camera, dt);
    }
  }

  public shapes(shapes: MapN<Shape>, shapeHits: MapN<number>, dt: number): void {
    for (const shape of shapes.values()) {
      const hitTimer = shapeHits.get(shape.id);
      shape.render(this.canvas, this.camera, hitTimer, dt);
    }
  }

  public deathScreen(death: Death, killer: Tank | undefined): void {
    const ctx = this.canvas.getCtx();
    const canvasD = this.canvas.getDimensions();
    const centerX = canvasD.width / 2;
    const centerY = canvasD.height / 2;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.fillRect(0, 0, canvasD.width, canvasD.height);

    const panelWidth = 500;
    const panelHeight = 280;
    const panelX = centerX - panelWidth / 2;
    const panelY = centerY - panelHeight / 2;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
    ctx.fillRect(panelX, panelY, panelWidth, panelHeight);

    ctx.fillStyle = '#c0c0c0';
    ctx.font = '32px Ubuntu, Arial, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('You were destroyed', centerX, panelY + 50);

    ctx.strokeStyle = '#555';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(panelX + 50, panelY + 80);
    ctx.lineTo(panelX + panelWidth - 50, panelY + 80);
    ctx.stroke();

    ctx.fillStyle = '#999';
    ctx.font = '16px Ubuntu, Arial, sans-serif';
    ctx.fillText('by', centerX, panelY + 105);
    ctx.fillStyle = '#fff';
    ctx.font = '22px Ubuntu, Arial, sans-serif';
    ctx.fillText(death.killerName, centerX, panelY + 130);

    const statsStartY = panelY + 170;
    const statHeight = 25;

    ctx.fillStyle = '#999';
    ctx.font = '14px Ubuntu, Arial, sans-serif';
    ctx.textAlign = 'right';
    ctx.fillText('Final Score:', centerX - 10, statsStartY);
    ctx.fillStyle = '#fff';
    ctx.textAlign = 'left';
    ctx.fillText(death.score.toLocaleString(), centerX + 10, statsStartY);

    ctx.fillStyle = '#999';
    ctx.textAlign = 'right';
    ctx.fillText('Level Achieved:', centerX - 10, statsStartY + statHeight);
    ctx.fillStyle = '#FFD34E';
    ctx.textAlign = 'left';
    ctx.fillText(`${death.level}`, centerX + 10, statsStartY + statHeight);

    ctx.fillStyle = '#999';
    ctx.textAlign = 'right';
    ctx.fillText('Tanks Destroyed:', centerX - 10, statsStartY + statHeight * 2);
    ctx.fillStyle = '#00B2E1';
    ctx.textAlign = 'left';
    ctx.fillText(`${death.kills}`, centerX + 10, statsStartY + statHeight * 2);

    ctx.fillStyle = '#888';
    ctx.font = '14px Ubuntu, Arial, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText('Press ENTER to respawn', centerX, panelY + panelHeight - 20);
  }

  public ui(latency: string, tanks: MapN<Tank>, localPlayerId: number | null): void {
    const ctx = this.canvas.getCtx();
    const localTank = tanks.get(localPlayerId ?? -1)!;

    ctx.textAlign = 'left';
    this.canvas.drawText(ctx, `Ping: ${latency}ms`, 10, 25, 14, 1, {textAlign: 'left', fontFamily: 'monospace'});
    this.canvas.drawText(ctx, `Tanks: ${tanks.size}`, 10, 45, 14, 1, {textAlign: 'left', fontFamily: 'monospace'});
    this.canvas.drawText(ctx, `Score: ${localTank?.xp}`, 10, 64, 14, 1, {textAlign: 'left', fontFamily: 'monospace'});

    this.renderLeaderboard(tanks.values().toArray(), localTank?.id || -1);
  }

  public renderStatPanel(tank: Tank): void {
    const ctx = this.canvas.getCtx();
    const panelX = 10;
    const panelY = 80;
    const lineHeight = 22;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
    ctx.fillRect(panelX, panelY, 200, lineHeight * 10);

    this.canvas.drawText(
      ctx,
      `Stat Points: ${tank.statPoints}`,
      panelX + 10,
      panelY + 20,
      14,
      1,
      {
        textAlign: 'left',
        fontWeight: 'bold',
      },
      '#FFD700',
      '#000'
    );

    for (let i = 0; i < STAT_NAMES.length; i++) {
      this.canvas.drawText(ctx, `[${i + 1}] ${STAT_NAMES[i]}`, panelX + 10, panelY + 45 + i * lineHeight, 12, 1, {
        textAlign: 'left',
        fontWeight: 'normal',
      });
    }
  }

  private renderLeaderboard(tanks: Tank[], localPlayerId: number): void {
    const ctx = this.canvas.getCtx();
    const sortedTanks = [...tanks].sort((a, b) => b.level * 1000 + b.xp - (a.level * 1000 + a.xp)).slice(0, 10);

    const x = this.canvas.getDimensions().width - 180;
    const y = 20;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.fillRect(x - 10, y - 10, 180, 30 + sortedTanks.length * 22);

    this.canvas.drawText(ctx, 'Leaderboard', x, y + 8, 14, 1, {textAlign: 'left', fontWeight: 'bold'});

    sortedTanks.forEach((tank, i) => {
      const isLocal = tank.id === localPlayerId;
      const color = isLocal ? '#FFD700' : '#fff';
      this.canvas.drawText(
        ctx,
        `${i + 1}. Lv.${tank.level}`,
        x,
        y + 30 + i * 22,
        12,
        1,

        {
          textAlign: 'left',
          fontWeight: 'normal',
        },

        color
      );
    });
  }

  public deathEffects(entities: Entities): void {
    const ctx = this.canvas.getCtx();

    for (const effect of entities.deathFX) {
      const screen = this.camera.worldToScreen(effect.pos);
      const screenRadius = effect.radius * this.camera.getScale() * effect.scale;
      const progress = effect.maxLifetime > 0 ? Math.max(0, Math.min(1, effect.lifetime / effect.maxLifetime)) : 1;

      ctx.save();
      ctx.globalAlpha = effect.alpha;
      ctx.translate(screen.x, screen.y);

      if (effect.type === 'bullet') {
        const drift = screenRadius * 3 * progress;
        ctx.translate(Math.cos(effect.angle) * drift, Math.sin(effect.angle) * drift);
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
      } else if (effect.type === 'shape') {
        ctx.rotate(effect.angle);
        ctx.beginPath();

        const sides = effect.sides || 3;
        if (sides === 4) {
          const half = screenRadius * 0.8;
          ctx.rect(-half, -half, half * 2, half * 2);
        } else {
          for (let i = 0; i < sides; i++) {
            const angle = (i * 2 * Math.PI) / sides - Math.PI / 2;
            const x = Math.cos(angle) * screenRadius;
            const y = Math.sin(angle) * screenRadius;
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.closePath();
        }

        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = this.canvas.darkenColor(effect.color);
        ctx.lineWidth = this.camera.lineWidth();
        ctx.stroke();
      } else if (effect.type === 'tank') {
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = this.canvas.darkenColor(effect.color);
        ctx.lineWidth = this.camera.lineWidth();
        ctx.stroke();
      }

      ctx.restore();
    }
  }

  public render(entities: Entities, pid: number, latency: string, death: Death | null, dt: number): void {
    const ctx = this.canvas.getCtx();
    const canvasD = this.canvas.getDimensions();
    ctx.fillStyle = '#CDCDCD';
    ctx.fillRect(0, 0, canvasD.width, canvasD.height);

    const localTank = entities.tanks.get(pid ?? -1);

    this.grid();
    this.worldBounds(this.bounds);
    this.shapes(entities.shapes, entities.shapeHitTimers, dt);
    this.bullets(entities.bullets, dt);
    this.tanks(entities.tanks, dt);
    this.deathEffects(entities);

    if (localTank) {
      this.xpBar.render(dt, this.canvas, localTank);
      if (localTank.statPoints > 0) this.renderStatPanel(localTank);
    }

    if (death) {
      let killer = entities.tanks.get(death.killerId);
      this.deathScreen(death, killer);
      return;
    }

    this.ui(latency, entities.tanks, pid);
  }
}

export type {Canvas, Camera};
