import {STAT_NAMES, type MapN, type Rect, type Vec2} from '@/types';
import {Camera} from './Camera';
import type {Tank, Bullet, Shape, DeathEffect} from '@/game/models';
import {ShapeType} from '@/game/models';

// must be aligned with server XP_PER_LEVEL
const XP_PER_LEVEL = [
  0, 30, 91, 174, 276, 394, 527, 675, 836, 1009, 1194, 1391, 1599, 1817, 2046, 2285, 2533, 2792, 3059, 3335, 3621, 3914,
  4217, 4528, 4847, 5174, 5509, 5852, 6203, 6561, 6927, 7300, 7680, 8068, 8462, 8864, 9273, 9688, 10111, 10540, 10975,
  11418, 11866, 12322, 12783, 13251, 13726, 14206, 14693, 15186,
];

export class Engine {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  public camera: Camera;
  private gridSize: number = 36;

  // ui state
  private playerName = '';
  private deathInfo: {killerName: string; level: number; score: number; kills: number} | null = null;
  private deathFX: DeathEffect[] = [];
  private xpBarPercent = 0;
  private xpBarPhase: 'normal' | 'fill' | 'reset' | 'progress' = 'normal';
  private displayedLevel = 1;

  constructor(canvas: HTMLCanvasElement, camera: Camera) {
    this.canvas = canvas;
    this.camera = camera;
    this.ctx = canvas.getContext('2d')!;
  }

  public grid(): void {
    const ctx = this.ctx;
    const bounds = this.camera.getBounds();

    ctx.strokeStyle = 'rgba(0, 0, 0, 0.1)';
    ctx.lineWidth = 1;

    const startX = Math.floor(bounds.left / this.gridSize) * this.gridSize;
    const startY = Math.floor(bounds.top / this.gridSize) * this.gridSize;

    for (let x = startX; x <= bounds.right; x += this.gridSize) {
      const screen = this.camera.worldToScreen({x, y: 0});
      ctx.beginPath();
      ctx.moveTo(screen.x, 0);
      ctx.lineTo(screen.x, this.canvas.height);
      ctx.stroke();
    }

    for (let y = startY; y <= bounds.bottom; y += this.gridSize) {
      const screen = this.camera.worldToScreen({x: 0, y});
      ctx.beginPath();
      ctx.moveTo(0, screen.y);
      ctx.lineTo(this.canvas.width, screen.y);
      ctx.stroke();
    }
  }

  public worldBounds(worldBounds: Rect): void {
    const ctx = this.ctx;
    const topLeft = this.camera.worldToScreen(worldBounds.min);
    const bottomRight = this.camera.worldToScreen(worldBounds.max);

    ctx.fillStyle = 'rgba(0, 0, 0, 0.2)';

    // top
    ctx.fillRect(0, 0, this.canvas.width, Math.max(0, topLeft.y));
    // bottom
    ctx.fillRect(0, bottomRight.y, this.canvas.width, this.canvas.height - bottomRight.y);
    // left
    ctx.fillRect(0, topLeft.y, Math.max(0, topLeft.x), bottomRight.y - topLeft.y);
    // right
    ctx.fillRect(bottomRight.x, topLeft.y, this.canvas.width - bottomRight.x, bottomRight.y - topLeft.y);
  }

  public shapes(dt: number, shapes: MapN<Shape>, shapeHits: MapN<number>): void {
    const ctx = this.ctx;

    for (const shape of shapes.values()) {
      const screen = this.camera.worldToScreen(shape.pos);
      const screenRadius = shape.radius * this.camera.getScale();

      // interpolate
      shape.pos.x += (shape.targetPos.x - shape.pos.x) * Math.min(1, dt * 15);
      shape.pos.y += (shape.targetPos.y - shape.pos.y) * Math.min(1, dt * 15);

      // angle interpolation
      let angleDiff = shape.targetAngle - shape.angle;
      while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
      while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
      shape.angle += angleDiff * Math.min(1, dt * 15);

      ctx.save();
      ctx.translate(screen.x, screen.y);
      ctx.rotate(shape.angle);

      // draw shape
      ctx.beginPath();
      if (shape.shapeType === ShapeType.Square) {
        const half = screenRadius * 0.8;
        ctx.rect(-half, -half, half * 2, half * 2);
      } else if (shape.shapeType === ShapeType.Triangle) {
        for (let i = 0; i < 3; i++) {
          const angle = (i * Math.PI * 2) / 3 - Math.PI / 2;
          const x = Math.cos(angle) * screenRadius;
          const y = Math.sin(angle) * screenRadius;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.closePath();
      } else if (shape.shapeType === ShapeType.Pentagon) {
        // pentagon
        for (let i = 0; i < 5; i++) {
          const angle = (i * Math.PI * 2) / 5 - Math.PI / 2;
          const x = Math.cos(angle) * screenRadius;
          const y = Math.sin(angle) * screenRadius;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.closePath();
      } else if (shape.shapeType === ShapeType.Hexagon) {
        for (let i = 0; i < 6; i++) {
          const angle = (i * Math.PI * 2) / 6 - Math.PI / 2;
          const x = Math.cos(angle) * screenRadius;
          const y = Math.sin(angle) * screenRadius;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.closePath();
      }

      // fill and stroke
      const hitTimer = shapeHits.get(shape.id);
      if (hitTimer !== undefined) {
        const flashIntensity = hitTimer / 0.2;
        ctx.fillStyle = blendTo(shape.color, '#FF0000', flashIntensity * 0.7);
      } else {
        ctx.fillStyle = shape.color;
      }
      ctx.fill();
      ctx.strokeStyle = darkenColor(shape.color);
      ctx.lineWidth = 4;
      ctx.stroke();

      ctx.restore();

      if (shape.health < shape.maxHealth) {
        this.renderHealthBar(
          screen.x,
          screen.y - screenRadius - 8,
          screenRadius * 2,
          4,
          shape.health / shape.maxHealth
        );
      }
    }
  }

  public bullets(dt: number, bullets: MapN<Bullet>): void {
    const ctx = this.ctx;

    for (const bullet of bullets.values()) {
      const screen = this.camera.worldToScreen(bullet.pos);
      const screenRadius = bullet.radius * this.camera.getScale();

      bullet.pos.x += (bullet.targetPos.x - bullet.pos.x) * Math.min(1, dt * 15);
      bullet.pos.y += (bullet.targetPos.y - bullet.pos.y) * Math.min(1, dt * 15);

      ctx.beginPath();
      ctx.arc(screen.x, screen.y, screenRadius, 0, Math.PI * 2);
      ctx.fillStyle = bullet.color;
      ctx.fill();
      ctx.strokeStyle = darkenColor(bullet.color);
      ctx.lineWidth = 4;
      ctx.stroke();
    }
  }

  public tanks(dt: number, tanks: MapN<Tank>, tankHeals: MapN<number>, localPlayerId: number | null): void {
    const ctx = this.ctx;

    for (const tank of tanks.values()) {
      const screen = this.camera.worldToScreen(tank.pos);
      const screenRadius = tank.radius * this.camera.getScale();

      // interpolate
      tank.pos.x += (tank.target.x - tank.pos.x) * Math.min(1, dt * 15);
      tank.pos.y += (tank.target.y - tank.pos.y) * Math.min(1, dt * 15);

      // angle interpolation
      let angleDiff = tank.targetAngle - tank.angle;
      while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
      while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
      tank.angle += angleDiff * Math.min(1, dt * 15);

      // barrel recoil
      if (tank.barrelRecoil > 0) tank.barrelRecoil = Math.max(0, tank.barrelRecoil - dt * 2); // 0.2s

      ctx.save();
      ctx.translate(screen.x, screen.y);

      // draw barrel
      const barrelLength = screenRadius * 1.9;
      const barrelWidth = screenRadius * 0.75;
      const recoilOffset = tank.barrelRecoil * screenRadius * 0.4;
      ctx.save();
      ctx.rotate(tank.angle);
      ctx.fillStyle = '#999999';
      ctx.strokeStyle = '#777777';
      ctx.lineWidth = 4;

      // recoil
      ctx.fillRect(-recoilOffset, -barrelWidth / 2, barrelLength, barrelWidth);
      ctx.strokeRect(-recoilOffset, -barrelWidth / 2, barrelLength, barrelWidth);
      ctx.restore();

      // tank body
      ctx.beginPath();
      ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
      ctx.fillStyle = tank.color;
      ctx.fill();
      ctx.strokeStyle = darkenColor(tank.color);
      ctx.lineWidth = 4;
      ctx.stroke();

      ctx.restore();

      // health bar
      if (tank.health < tank.maxHealth) {
        const healTimer = tankHeals.get(tank.id) ?? 0;
        const flashProgress = healTimer > 0 ? Math.max(0, 1 - healTimer / 0.4) : 0;
        this.renderHealthBar(
          screen.x,
          screen.y - screenRadius - 10,
          screenRadius * 2.5,
          6,
          tank.health / tank.maxHealth,
          '#4DC453',
          flashProgress
        );
      }

      drawText(ctx, `${tank.level}`, screen.x, screen.y, 12, 2);
      drawText(ctx, tank.name, screen.x, screen.y + screenRadius + 15, 12, 2, {fontWeight: 'normal'});
    }
  }

  private renderHealthBar(
    x: number,
    y: number,
    width: number,
    height: number,
    percent: number,
    color: string = '#59BD5E',
    flashProgress: number = 0
  ): void {
    const ctx = this.ctx;
    const clampedPercent = Math.max(0, Math.min(1, percent));

    const left = x - width / 2;

    // bg
    ctx.fillStyle = '#555';
    ctx.fillRect(left, y, width, height);

    // fill
    ctx.fillStyle = color;
    ctx.fillRect(left, y, width * clampedPercent, height);

    // flash
    if (flashProgress > 0) {
      const progress = Math.max(0, Math.min(1, flashProgress));
      const sweepWidth = Math.max(8, width * 0.25);
      const sweepCenter = left + progress * width;
      const sweepLeft = sweepCenter - sweepWidth / 2;
      const sweepRight = sweepCenter + sweepWidth / 2;

      const overlayLeft = Math.max(left, sweepLeft);
      const overlayRight = Math.min(left + width, sweepRight);
      const overlayWidth = Math.max(0, overlayRight - overlayLeft);

      if (overlayWidth > 0) {
        ctx.save();
        const g = ctx.createLinearGradient(overlayLeft, 0, overlayLeft + overlayWidth, 0);
        g.addColorStop(0, 'rgba(255,255,255,0)');
        g.addColorStop(0.5, 'rgba(255, 255, 255, 0.1)');
        g.addColorStop(1, 'rgba(255,255,255,0)');
        ctx.fillStyle = g;
        ctx.globalCompositeOperation = 'lighter';
        ctx.fillRect(overlayLeft, y, overlayWidth, height);
        ctx.restore();
      }
    }

    // border
    ctx.strokeStyle = '#333';
    ctx.lineWidth = 1;
    ctx.strokeRect(left, y, width, height);
  }

  public deathScreen(): void {
    if (!this.deathInfo) return;

    const ctx = this.ctx;
    const centerX = this.canvas.width / 2;
    const centerY = this.canvas.height / 2;

    ctx.fillStyle = 'rgba(180, 40, 40, 0.3)';
    ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);

    const panelWidth = 400;
    const panelHeight = 320;
    const panelX = centerX - panelWidth / 2;
    const panelY = centerY - panelHeight / 2;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.beginPath();
    ctx.roundRect(panelX + 5, panelY + 5, panelWidth, panelHeight, 15);
    ctx.fill();

    ctx.fillStyle = 'rgba(30, 30, 30, 0.95)';
    ctx.strokeStyle = '#e74c3c';
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.roundRect(panelX, panelY, panelWidth, panelHeight, 15);
    ctx.fill();
    ctx.stroke();

    ctx.font = '60px Arial';
    ctx.textAlign = 'center';
    ctx.fillText('!', centerX, panelY + 70);

    ctx.fillStyle = '#e74c3c';
    ctx.font = 'bold 42px Arial';
    ctx.fillText('YOU DIED', centerX, panelY + 120);

    ctx.fillStyle = '#aaa';
    ctx.font = '18px Arial';
    ctx.fillText('Killed by', centerX, panelY + 155);
    ctx.fillStyle = '#fff';
    ctx.font = 'bold 24px Arial';
    ctx.fillText(this.deathInfo.killerName, centerX, panelY + 185);

    const statY = panelY + 230;
    const statSpacing = 110;

    ctx.fillStyle = '#f1c40f';
    ctx.font = 'bold 28px Arial';
    ctx.fillText(`${this.deathInfo.level}`, centerX - statSpacing, statY);
    ctx.fillStyle = '#888';
    ctx.font = '14px Arial';
    ctx.fillText('LEVEL', centerX - statSpacing, statY + 20);

    ctx.fillStyle = '#3498db';
    ctx.font = 'bold 28px Arial';
    ctx.fillText(`${this.deathInfo.score.toLocaleString()}`, centerX, statY);
    ctx.fillStyle = '#888';
    ctx.font = '14px Arial';
    ctx.fillText('SCORE', centerX, statY + 20);

    ctx.fillStyle = '#e74c3c';
    ctx.font = 'bold 28px Arial';
    ctx.fillText(`${this.deathInfo.kills}`, centerX + statSpacing, statY);
    ctx.fillStyle = '#888';
    ctx.font = '14px Arial';
    ctx.fillText('KILLS', centerX + statSpacing, statY + 20);

    const btnWidth = 200;
    const btnHeight = 45;
    const btnX = centerX - btnWidth / 2;
    const btnY = panelY + panelHeight - 60;

    ctx.fillStyle = '#2ecc71';
    ctx.beginPath();
    ctx.roundRect(btnX, btnY, btnWidth, btnHeight, 8);
    ctx.fill();

    ctx.fillStyle = '#fff';
    ctx.font = 'bold 18px Arial';
    ctx.fillText('Press ENTER to respawn', centerX, btnY + 30);
  }

  public ui(dt: number, latency: number, tanks: MapN<Tank>, localPlayerId: number | null): void {
    const ctx = this.ctx;
    const localTank = tanks.get(localPlayerId || -1)!;

    // ping
    ctx.textAlign = 'left';
    drawText(ctx, `Ping: ${latency}ms`, 10, 25, 14, 1, {textAlign: 'left', fontFamily: 'monospace'});
    drawText(ctx, `Tanks: ${tanks.size}`, 10, 45, 14, 1, {textAlign: 'left', fontFamily: 'monospace'});
    drawText(ctx, `Score: ${localTank?.xp}`, 10, 64, 14, 1, {textAlign: 'left', fontFamily: 'monospace'});

    if (localTank) {
      this.renderXPBar(localTank, dt);
      if (localTank.statPoints > 0) this.renderStatPanel(localTank);
    }

    this.renderLeaderboard(tanks.values().toArray(), localTank?.id || -1);
  }

  private renderXPBar(tank: Tank, dt: number): void {
    const ctx = this.ctx;
    const barWidth = 300;
    const barHeight = 20;
    const radius = 10;

    const x = (this.canvas.width - barWidth) / 2;
    const y = this.canvas.height - 50;

    const xpCurrentLevel = XP_PER_LEVEL[tank.level - 1] ?? 0;
    const xpNextLevel = XP_PER_LEVEL[tank.level] ?? xpCurrentLevel;

    const rawProgress = (tank.xp - xpCurrentLevel) / (xpNextLevel - xpCurrentLevel);

    const targetPercent = Math.max(0, Math.min(1, rawProgress));

    if (tank.level !== this.displayedLevel && this.xpBarPhase === 'normal') {
      this.xpBarPhase = 'fill';
    }

    const speed = 3 * dt;
    const smooth = 1 - Math.exp(-dt * 4);

    switch (this.xpBarPhase) {
      case 'normal':
        this.xpBarPercent += (targetPercent - this.xpBarPercent) * smooth;
        break;

      case 'fill':
        this.xpBarPercent += speed;
        if (this.xpBarPercent >= 1) {
          this.xpBarPercent = 1;
          this.displayedLevel = tank.level;
          this.xpBarPhase = 'reset';
        }
        break;

      case 'reset':
        this.xpBarPercent -= speed;
        if (this.xpBarPercent <= 0) {
          this.xpBarPercent = 0;
          this.xpBarPhase = 'progress';
        }
        break;

      case 'progress':
        this.xpBarPercent += (targetPercent - this.xpBarPercent) * smooth;
        if (Math.abs(this.xpBarPercent - targetPercent) < 0.01) {
          this.xpBarPhase = 'normal';
        }
        break;
    }

    // render

    // bg
    ctx.fillStyle = '#444';
    roundRect(ctx, x, y, barWidth, barHeight, radius);
    ctx.fill();

    // xp bar
    if (this.xpBarPercent > 0) {
      ctx.fillStyle = '#FFD700';
      roundRect(ctx, x, y, barWidth * this.xpBarPercent, barHeight, radius);
      ctx.fill();
    }
    ctx.strokeStyle = '#222';
    ctx.lineWidth = 2;
    roundRect(ctx, x, y, barWidth, barHeight, radius);
    ctx.stroke();

    drawText(ctx, `Level ${this.displayedLevel}`, this.canvas.width / 2, y + barHeight / 2, 14, 3);
  }

  private renderStatPanel(tank: Tank): void {
    const ctx = this.ctx;
    const panelX = 10;
    const panelY = 80;
    const lineHeight = 22;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
    ctx.fillRect(panelX, panelY, 200, lineHeight * 10);

    drawText(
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
      drawText(ctx, `[${i + 1}] ${STAT_NAMES[i]}`, panelX + 10, panelY + 45 + i * lineHeight, 12, 1, {
        textAlign: 'left',
        fontWeight: 'normal',
      });
    }
  }

  private renderLeaderboard(tanks: Tank[], localPlayerId: number): void {
    const ctx = this.ctx;
    const sortedTanks = [...tanks].sort((a, b) => b.level * 1000 + b.xp - (a.level * 1000 + a.xp)).slice(0, 10);

    const x = this.canvas.width - 180;
    const y = 20;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.fillRect(x - 10, y - 10, 180, 30 + sortedTanks.length * 22);

    drawText(ctx, 'Leaderboard', x, y + 8, 14, 1, {textAlign: 'left', fontWeight: 'bold'});

    sortedTanks.forEach((tank, i) => {
      const isLocal = tank.id === localPlayerId;
      const color = isLocal ? '#FFD700' : '#fff';
      drawText(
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

  // death effects
  public deathEffects(): void {
    const ctx = this.ctx;

    for (const effect of this.deathFX) {
      const screen = this.camera.worldToScreen(effect.pos);
      const screenRadius = effect.radius * this.camera.getScale() * effect.scale;

      ctx.save();
      ctx.globalAlpha = effect.alpha;
      ctx.translate(screen.x, screen.y);

      if (effect.type === 'bullet') {
        // circle
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
      } else if (effect.type === 'shape') {
        ctx.rotate(effect.angle);
        ctx.beginPath();

        if (effect.shapeType === ShapeType.Square) {
          const half = screenRadius * 0.8;
          ctx.rect(-half, -half, half * 2, half * 2);
        } else if (effect.shapeType === ShapeType.Triangle) {
          for (let i = 0; i < 3; i++) {
            const angle = (i * 2 * Math.PI) / 3 - Math.PI / 2;
            const x = Math.cos(angle) * screenRadius;
            const y = Math.sin(angle) * screenRadius;
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.closePath();
        } else if (effect.shapeType === ShapeType.Pentagon) {
          for (let i = 0; i < 5; i++) {
            const angle = (i * 2 * Math.PI) / 5 - Math.PI / 2;
            const x = Math.cos(angle) * screenRadius;
            const y = Math.sin(angle) * screenRadius;
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.closePath();
        }

        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = darkenColor(effect.color);
        ctx.lineWidth = 3;
        ctx.stroke();
      } else if (effect.type === 'tank') {
        // tank body
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = darkenColor(effect.color);
        ctx.lineWidth = 3;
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
    shapeType?: number,
    angle: number = 0
  ): void {
    const maxLifetime = type === 'bullet' ? 0.15 : 0.3;
    this.deathFX.push({
      pos,
      radius,
      color,
      type,
      shapeType,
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

function darkenColor(hex: string, amount: number = 0.2): string {
  const num = parseInt(hex.replace('#', ''), 16);
  const r = Math.max(0, (num >> 16) - Math.floor(255 * amount));
  const g = Math.max(0, ((num >> 8) & 0xff) - Math.floor(255 * amount));
  const b = Math.max(0, (num & 0xff) - Math.floor(255 * amount));
  return `#${((r << 16) | (g << 8) | b).toString(16).padStart(6, '0')}`;
}

function blendTo(hex1: string, hex2: string, intensity: number): string {
  const num1 = parseInt(hex1.replace('#', ''), 16);
  const r1 = (num1 >> 16) & 0xff;
  const g1 = (num1 >> 8) & 0xff;
  const b1 = num1 & 0xff;

  const num2 = parseInt(hex2.replace('#', ''), 16);
  const r2 = (num2 >> 16) & 0xff;
  const g2 = (num2 >> 8) & 0xff;
  const b2 = num2 & 0xff;

  const newR = Math.round(r1 + (r2 - r1) * intensity);
  const newG = Math.round(g1 + (g2 - g1) * intensity);
  const newB = Math.round(b1 + (b2 - b1) * intensity);

  return `#${((newR << 16) | (newG << 8) | newB).toString(16).padStart(6, '0')}`;
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

function drawText(
  ctx: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  size: number = 12,
  outlineSize: number = 1,
  options?: {
    textAlign?: 'left' | 'center' | 'right';
    fontWeight?: 'normal' | 'bold';
    fontFamily?: string;
  },
  color: string = '#fff',
  outlineColor: string = '#222'
) {
  const {textAlign = 'center', fontWeight = 'bold', fontFamily = 'Arial'} = options || {};

  ctx.font = `${fontWeight} ${size}px ${fontFamily}`;
  ctx.textAlign = textAlign;
  ctx.textBaseline = 'middle';

  if (outlineSize > 0) {
    ctx.lineWidth = outlineSize;
    ctx.strokeStyle = outlineColor;
    ctx.strokeText(text, x, y);
  }

  ctx.fillStyle = color;
  ctx.fillText(text, x, y);
}
