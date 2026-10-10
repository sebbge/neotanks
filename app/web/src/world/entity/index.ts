import type {Vec2} from '@/types';
import type {Canvas} from '@/world';

export interface DeathEffect {
  pos: Vec2;
  vel: Vec2;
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

export const HEALTH_MAX = 100;

type HealtBarPhase = 'normal' | 'damage' | 'recovery';
export class HealthBar {
  private display: number;
  private phase: HealtBarPhase;
  private color: string = '#85E37D'; //TODO: palette
  private healTimer: number = 0;

  constructor(display: number) {
    this.display = display;
    this.phase = 'normal';
  }

  public getValue(): number {
    return this.display;
  }

  public setPhase(newPhase: HealtBarPhase) {
    this.phase = newPhase;
  }

  public update(dt: number, health: number, maxHealth: number) {
    const healthPercent = health / maxHealth;
    const displayedPercent = this.display / maxHealth;

    if (healthPercent < displayedPercent && this.phase === 'normal') this.phase = 'damage';

    const factor = health <= 0 ? 12 : 16;
    const smooth = 1 - Math.exp(-dt * factor);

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

  public render(
    canvas: Canvas,
    health: number,
    maxHealth: number,
    x: number,
    y: number,
    width: number,
    height: number
  ) {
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

    ctx.fillStyle = '#555';
    ctx.fillRect(left - 2, y - 2, width + 4, height + 4);

    if (this.phase === 'damage' && clampedActual < clampedDisplayed) {
      ctx.fillStyle = this.color;
      ctx.fillRect(left + width * clampedActual, y, width * (clampedDisplayed - clampedActual), height);
    }

    ctx.fillStyle = this.color;
    ctx.fillRect(left, y, width * clampedActual, height);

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

    ctx.strokeStyle = '#444';
    ctx.lineWidth = 2;
    canvas.roundRect(ctx, left, y, width, height, radius);
    ctx.stroke();
  }
}

import {Tank} from './Tank';
import {Bullet} from './Bullet';
import {Shape} from './Shape';

import type {MapN} from '@/types';
export type Entity = Tank | Shape | Bullet;

export class Entities {
  public slots: (Entity | undefined)[] = [];
  public tanks: MapN<Tank> = new Map();
  public bullets: MapN<Bullet> = new Map();
  public shapes: MapN<Shape> = new Map();
  public dying: (Tank | Shape)[] = [];
  public deathFX: MapN<DeathEffect> = new Map();
  private nextFX = 0;

  public get(slot: number): Entity | undefined {
    return this.slots[slot];
  }

  public put(entity: Entity) {
    const slot = entity.slot;
    if (this.slots[slot]) this.take(slot);
    this.slots[slot] = entity;
    if (entity instanceof Tank) this.tanks.set(slot, entity);
    else if (entity instanceof Shape) this.shapes.set(slot, entity);
    else this.bullets.set(slot, entity);
  }

  public take(slot: number): Entity | undefined {
    const entity = this.slots[slot];
    if (!entity) return undefined;
    this.slots[slot] = undefined;
    this.tanks.delete(slot);
    this.shapes.delete(slot);
    this.bullets.delete(slot);
    return entity;
  }

  public addFX(effect: DeathEffect) {
    this.deathFX.set(this.nextFX++, effect);
  }

  public clear() {
    this.slots.length = 0;
    this.tanks.clear();
    this.bullets.clear();
    this.shapes.clear();
    this.dying.length = 0;
    this.deathFX.clear();
  }
}

export {Tank, Bullet, Shape};
export type {TankStat} from './Tank';
