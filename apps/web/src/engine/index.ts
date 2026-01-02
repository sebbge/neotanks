import type {MapN, Rect, Vec2} from '@/types';
import {STAT_NAMES} from '@/types';

import {Tank, Bullet, Shape, type DeathEffect} from '@/game/entity';

import type {RenderDefs} from '@/protocol';
import type {Death} from '@/protocol/input';

import {Canvas} from './Canvas';
export type {Canvas} from './Canvas';

export class Engine {
  public canvas: Canvas;

  public defs: RenderDefs;

  private gridSize: number = 36;

  private deathFX: DeathEffect[] = [];

  constructor(canvas: HTMLCanvasElement, defs: RenderDefs) {
    this.canvas = new Canvas(canvas);
    this.defs = defs;
  }

  private worldLineWidth(px: number): number {
    return px * this.canvas.camera.getScale();
  }

  public grid(): void {
    const ctx = this.canvas.getCtx();
    const bounds = this.canvas.camera.getBounds();

    ctx.strokeStyle = 'rgba(0, 0, 0, 0.1)';
    ctx.lineWidth = 1;

    const startX = Math.floor(bounds.left / this.gridSize) * this.gridSize;
    const startY = Math.floor(bounds.top / this.gridSize) * this.gridSize;

    let canvasD = this.canvas.getDimensions();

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

  public worldBounds(worldBounds: Rect): void {
    const ctx = this.canvas.getCtx();
    const topLeft = this.canvas.camera.worldToScreen(worldBounds.min);
    const bottomRight = this.canvas.camera.worldToScreen(worldBounds.max);

    const canvasD = this.canvas.getDimensions();

    ctx.fillStyle = 'rgba(0, 0, 0, 0.2)';
    ctx.fillRect(0, 0, canvasD.width, Math.max(0, topLeft.y));
    ctx.fillRect(0, bottomRight.y, canvasD.width, canvasD.height - bottomRight.y);
    ctx.fillRect(0, topLeft.y, Math.max(0, topLeft.x), bottomRight.y - topLeft.y);
    ctx.fillRect(bottomRight.x, topLeft.y, canvasD.width - bottomRight.x, bottomRight.y - topLeft.y);
  }

  // entities
  public tanks(dt: number, tanks: MapN<Tank>): void {
    const ctx = this.canvas.getCtx();
    for (const tank of tanks.values()) {
      tank.healthBar.update(dt, tank.health, tank.maxHealth);

      const screen = this.canvas.camera.worldToScreen(tank.pos);
      const screenRadius = tank.radius * this.canvas.camera.getScale();

      // interpolate
      tank.interpolate(dt);
      ctx.save();
      ctx.translate(screen.x, screen.y);

      const tankDef = this.defs.tanks.find((d) => d.mId === tank.kindId);
      const cannons = tankDef?.cannons?.length ? tankDef.cannons : null;

      ctx.fillStyle = '#999999';
      ctx.strokeStyle = '#777777';
      ctx.lineWidth = this.worldLineWidth(3);

      if (cannons) {
        for (let i = 0; i < cannons.length; i++) {
          const c = cannons[i];
          if (!c) continue;
          const recoilOffset = (tank.recoils[i] ?? 0) * screenRadius * c.retract;

          const polyRadius = c.bbox.radius * this.canvas.camera.getScale();
          const verts = c.bbox.vertices;

          ctx.save();
          ctx.rotate(tank.angle + c.angleOffset);
          ctx.translate(c.dist.x * screenRadius, c.dist.y * screenRadius);
          ctx.translate(-recoilOffset, 0);

          if (verts.length >= 3) {
            ctx.beginPath();
            for (let vi = 0; vi < verts.length; vi++) {
              const v = verts[vi]!;
              const x = v.x * polyRadius;
              const y = v.y * polyRadius;
              if (vi === 0) ctx.moveTo(x, y);
              else ctx.lineTo(x, y);
            }
            ctx.closePath();
            ctx.fill();
            ctx.stroke();
          }
          ctx.restore();
        }
      }

      // tank body
      const bodySides = tankDef?.bbox?.sides ?? 0;

      ctx.save();
      ctx.rotate(tank.angle);
      ctx.beginPath();

      if (bodySides === 0) ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
      else if (bodySides === 4) {
        const half = screenRadius * 0.8;
        ctx.rect(-half, -half, half * 2, half * 2);
      } else {
        for (let i = 0; i < bodySides; i++) {
          const angle = (i * Math.PI * 2) / bodySides - Math.PI / 2;
          const x = Math.cos(angle) * screenRadius;
          const y = Math.sin(angle) * screenRadius;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.closePath();
      }

      ctx.fillStyle = tank.color;
      ctx.fill();
      ctx.strokeStyle = this.canvas.darkenColor(tank.color);
      ctx.lineWidth = this.worldLineWidth(3);
      ctx.stroke();
      ctx.restore();

      ctx.restore();

      if (tank.health < tank.maxHealth) {
        tank.healthBar.render(
          this.canvas,
          tank.health,
          tank.maxHealth,
          screen.x,
          screen.y - screenRadius - 12,
          screenRadius * 2.4,
          6
        );
      }

      this.canvas.drawText(ctx, `${tank.level}`, screen.x, screen.y, 12, 2);
      this.canvas.drawText(ctx, tank.name, screen.x, screen.y + screenRadius + 15, 12, 2, {fontWeight: 'normal'});
    }
  }

  public bullets(dt: number, bullets: MapN<Bullet>): void {
    const ctx = this.canvas.getCtx();

    for (const bullet of bullets.values()) {
      const screen = this.canvas.camera.worldToScreen(bullet.pos);
      const screenRadius = bullet.radius * this.canvas.camera.getScale();

      bullet.interpolate(dt);

      ctx.beginPath();
      ctx.arc(screen.x, screen.y, screenRadius, 0, Math.PI * 2);
      ctx.fillStyle = bullet.color;
      ctx.fill();
      ctx.strokeStyle = this.canvas.darkenColor(bullet.color);
      ctx.lineWidth = this.worldLineWidth(3);
      ctx.stroke();
    }
  }

  public shapes(dt: number, shapes: MapN<Shape>, shapeHits: MapN<number>): void {
    const ctx = this.canvas.getCtx();

    for (const shape of shapes.values()) {
      shape.healthBar.update(dt, shape.health, shape.maxHealth);

      const screen = this.canvas.camera.worldToScreen(shape.pos);
      const screenRadius = shape.radius * this.canvas.camera.getScale();

      shape.interpolate(dt);
      ctx.save();
      ctx.translate(screen.x, screen.y);
      ctx.rotate(shape.angle);

      ctx.beginPath();
      const sides = shape.sides;
      if (sides === 4) {
        const half = screenRadius * 0.8;
        ctx.rect(-half, -half, half * 2, half * 2);
      } else {
        for (let i = 0; i < sides; i++) {
          const angle = (i * Math.PI * 2) / sides - Math.PI / 2;
          const x = Math.cos(angle) * screenRadius;
          const y = Math.sin(angle) * screenRadius;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.closePath();
      }

      const hitTimer = shapeHits.get(shape.id);
      if (hitTimer !== undefined) {
        const flashIntensity = hitTimer / 0.2;
        ctx.fillStyle = this.canvas.blendTo(shape.color, '#FF0000', flashIntensity * 0.7);
      } else {
        ctx.fillStyle = shape.color;
      }
      ctx.fill();
      ctx.strokeStyle = this.canvas.darkenColor(shape.color);
      ctx.lineWidth = this.worldLineWidth(3);
      ctx.stroke();

      ctx.restore();

      if (shape.health < shape.maxHealth) {
        shape.healthBar.render(
          this.canvas,
          shape.health,
          shape.maxHealth,
          screen.x,
          screen.y - screenRadius - 12,
          screenRadius * 1.8,
          6
        );
      }
    }
  }

  // misc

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

  public deathEffects(): void {
    const ctx = this.canvas.getCtx();

    for (const effect of this.deathFX) {
      const screen = this.canvas.camera.worldToScreen(effect.pos);
      const screenRadius = effect.radius * this.canvas.camera.getScale() * effect.scale;

      ctx.save();
      ctx.globalAlpha = effect.alpha;
      ctx.translate(screen.x, screen.y);

      if (effect.type === 'bullet') {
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
        ctx.lineWidth = this.worldLineWidth(3);
        ctx.stroke();
      } else if (effect.type === 'tank') {
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = this.canvas.darkenColor(effect.color);
        ctx.lineWidth = this.worldLineWidth(3);
        ctx.stroke();
      }

      ctx.restore();
    }
  }

  public createDeathEffect(
    pos: Vec2,
    radius: number,
    color: string,
    type: 'tank' | 'bullet' | 'shape',
    sides?: number,
    angle: number = 0
  ): void {
    const maxLifetime = type === 'bullet' ? 0.15 : 0.3;
    this.deathFX.push({
      pos,
      radius,
      color,
      type,
      sides,
      angle,
      alpha: 1,
      scale: 1,
      lifetime: 0,
      maxLifetime,
    });
  }

  public updateDeathEffects(dt: number): void {
    for (let i = this.deathFX.length - 1; i >= 0; i--) {
      const effect = this.deathFX[i]!;
      effect.lifetime += dt;

      const progress = effect.lifetime / effect.maxLifetime;
      effect.alpha = 1 - progress;
      effect.scale = 1 + progress * 0.5;

      if (effect.lifetime >= effect.maxLifetime) {
        this.deathFX.splice(i, 1);
      }
    }
  }
}
