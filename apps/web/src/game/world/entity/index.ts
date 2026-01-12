import type {Vec2} from '@/types';
import type {Canvas} from '@/game/world';

export interface DeathEffect {
  pos: Vec2;
  radius: number;
  color: string;
  type: 'tank' | 'bullet' | 'shape';
  sides?: number;
  angle: number;
  alpha: number;
  scale: number;
  lifetime: number;
  maxLifetime: number;
}

type HealtBarPhase = 'normal' | 'damage' | 'recovery';
export class HealthBar {
  private display: number;
  private phase: HealtBarPhase;
  private color: string = '#59BD5E';
  private healTimer: number = 0;

  constructor(display: number) {
    this.display = display;
    this.phase = 'normal';
  }

  setPhase(newPhase: HealtBarPhase) {
    this.phase = newPhase;
  }

  update(dt: number, health: number, maxHealth: number) {
    const healthPercent = health / maxHealth;
    const displayedPercent = this.display / maxHealth;

    if (healthPercent < displayedPercent && this.phase === 'normal') this.phase = 'damage';

    // health bar animation
    const smooth = 1 - Math.exp(-dt * 8);

    if (this.phase === 'damage') {
      this.display += (health - this.display) * smooth;

      if (Math.abs(this.display - health) < 0.1) {
        this.display = health;
        this.phase = 'recovery';
      }
    } else if (this.phase === 'recovery') {
      this.display = health;
      this.phase = 'normal';
    } else this.display = health;
  }

  render(canvas: Canvas, health: number, maxHealth: number, x: number, y: number, width: number, height: number) {
    const displayedPercent = this.display / maxHealth;
    const actualPercent = health / maxHealth;

    const ctx = canvas.getCtx();
    const clampedDisplayed = Math.max(0, Math.min(1, displayedPercent));
    const clampedActual = Math.max(0, Math.min(1, actualPercent));

    const left = x - width / 2;
    const radius = height / 2;

    ctx.save();

    canvas.roundRect(ctx, left - 1, y - 1, width + 2, height + 2, radius + 1);
    ctx.clip();

    // bg
    ctx.fillStyle = '#555';
    ctx.fillRect(left - 2, y - 2, width + 4, height + 4);

    if (this.phase === 'damage' && clampedActual < clampedDisplayed) {
      ctx.fillStyle = this.color;
      ctx.fillRect(left + width * clampedActual, y, width * (clampedDisplayed - clampedActual), height);
    }

    // fill
    ctx.fillStyle = this.color;
    ctx.fillRect(left, y, width * clampedActual, height);

    // flash
    const flash = this.healTimer > 0 ? Math.max(0, 1 - this.healTimer / 0.4) : 0;
    if (flash > 0) {
      const progress = Math.max(0, Math.min(1, flash));
      const sweepWidth = Math.max(8, width * 0.25);
      const sweepCenter = left + progress * width;
      const sweepLeft = sweepCenter - sweepWidth / 2;
      const sweepRight = sweepCenter + sweepWidth / 2;

      const overlayLeft = Math.max(left - 2, sweepLeft);
      const overlayRight = Math.min(left + width + 2, sweepRight);
      const overlayWidth = Math.max(0, overlayRight - overlayLeft);

      if (overlayWidth > 0) {
        const g = ctx.createLinearGradient(overlayLeft, 0, overlayLeft + overlayWidth, 0);
        g.addColorStop(0, 'rgba(255,255,255,0)');
        g.addColorStop(0.5, 'rgba(255, 255, 255, 0.1)');
        g.addColorStop(1, 'rgba(255,255,255,0)');
        ctx.fillStyle = g;
        ctx.globalCompositeOperation = 'lighter';
        ctx.fillRect(overlayLeft, y - 2, overlayWidth, height + 4);
      }
    }

    ctx.restore();

    // border
    ctx.strokeStyle = '#333';
    ctx.lineWidth = 1;
    canvas.roundRect(ctx, left, y, width, height, radius);
    ctx.stroke();
  }
}

//- XP

// must be aligned with server XP_PER_LEVEL
const XP_PER_LEVEL = [
  0, 30, 91, 174, 276, 394, 527, 675, 836, 1009, 1194, 1391, 1599, 1817, 2046, 2285, 2533, 2792, 3059, 3335, 3621, 3914,
  4217, 4528, 4847, 5174, 5509, 5852, 6203, 6561, 6927, 7300, 7680, 8068, 8462, 8864, 9273, 9688, 10111, 10540, 10975,
  11418, 11866, 12322, 12783, 13251, 13726, 14206, 14693, 15186,
];

import {Tank, LocalPlayer} from './Tank';
import {Bullet} from './Bullet';
import {Shape} from './Shape';

type XPBarPhase = 'normal' | 'fill' | 'reset' | 'progress';
export class XPBar {
  public phase: XPBarPhase;
  public level: number;
  public percent: number;

  constructor(percent: number) {
    this.phase = 'normal';
    this.level = 1;
    this.percent = percent;
  }

  public render(canvas: Canvas, tank: Tank, dt: number): void {
    const ctx = canvas.getCtx();
    const canvasD = canvas.getDimensions();
    const barWidth = 300;
    const barHeight = 20;
    const radius = 10;

    const x = (canvasD.width - barWidth) / 2;
    const y = canvasD.height - 50;

    const xpCurrentLevel = XP_PER_LEVEL[tank.level - 1] ?? 0;
    const xpNextLevel = XP_PER_LEVEL[tank.level] ?? xpCurrentLevel;

    const rawProgress = (tank.xp - xpCurrentLevel) / (xpNextLevel - xpCurrentLevel);

    const targetPercent = Math.max(0, Math.min(1, rawProgress));

    if (tank.level !== this.level && this.phase === 'normal') {
      this.phase = 'fill';
    }

    const speed = 3 * dt;
    const smooth = 1 - Math.exp(-dt * 4);

    switch (this.phase) {
      case 'normal':
        this.percent += (targetPercent - this.percent) * smooth;
        break;

      case 'fill':
        this.percent += speed;
        if (this.percent >= 1) {
          this.percent = 1;
          this.level = tank.level;
          this.phase = 'reset';
        }
        break;

      case 'reset':
        this.percent -= speed;
        if (this.percent <= 0) {
          this.percent = 0;
          this.phase = 'progress';
        }
        break;

      case 'progress':
        this.percent += (targetPercent - this.percent) * smooth;
        if (Math.abs(this.percent - targetPercent) < 0.01) {
          this.phase = 'normal';
        }
        break;
    }

    // render

    // bg
    ctx.fillStyle = '#444';
    canvas.roundRect(ctx, x, y, barWidth, barHeight, radius);
    ctx.fill();

    // xp bar
    if (this.percent > 0) {
      ctx.fillStyle = '#FFD700';
      canvas.roundRect(ctx, x, y, barWidth * this.percent, barHeight, radius);
      ctx.fill();
    }
    ctx.strokeStyle = '#222';
    ctx.lineWidth = 2;
    canvas.roundRect(ctx, x, y, barWidth, barHeight, radius);
    ctx.stroke();

    canvas.drawText(ctx, `Level ${this.level}`, canvasD.width / 2, y + barHeight / 2, 14, 3);
  }
}

import type {MapN} from '@/types';
export class Entities {
  public tanks: MapN<Tank> = new Map();
  public tankHealTimers: MapN<number> = new Map();
  public bullets: MapN<Bullet> = new Map();
  public shapes: MapN<Shape> = new Map();
  public shapeHitTimers: MapN<number> = new Map();
  public deathFX: DeathEffect[] = [];
}

export {Tank, LocalPlayer, Bullet, Shape};
