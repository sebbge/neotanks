import type {Canvas} from '@/world';

import {Rect} from '@/types';

import {HealthBar, HEALTH_MAX} from '.';
import {NetEntity} from './NetEntity';
import {shapeOutline} from './outline';

export class Shape extends NetEntity {
  public angle = 0;
  public health = HEALTH_MAX;
  public maxHealth = HEALTH_MAX;
  public hitTimer = 0;

  public healthBar: HealthBar = new HealthBar(HEALTH_MAX);

  constructor(
    slot: number,
    tick: number,
    public sides: number,
    public radius: number,
    public color: string
  ) {
    super(slot, tick);
  }

  public setHealth(health: number) {
    if (health < this.health) this.hitTimer = 0.2;
    this.health = health;
  }

  public render(canvas: Canvas, bounds: Rect | null, renderTick: number, dt: number) {
    this.healthBar.update(dt, this.health, this.maxHealth);
    this.hitTimer = Math.max(0, this.hitTimer - dt);

    this.advance(renderTick, dt);
    this.angle = this.track.angle(renderTick);
    if (bounds) {
      const clamped = bounds.clampCircle(this.pos, this.radius);
      this.pos.x = clamped.x;
      this.pos.y = clamped.y;
    }

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();

    let color = this.color;
    if (this.hitTimer > 0) {
      const flashIntensity = this.hitTimer / 0.2;
      color = canvas.blendTo(this.color, '#FF0000', flashIntensity * 0.7);
    }
    this.paint(canvas, screen.x, screen.y, screenRadius, color);

    if (this.health < this.maxHealth) {
      this.healthBar.render(
        canvas,
        this.health,
        this.maxHealth,
        screen.x,
        screen.y + screenRadius + 14,
        screenRadius * 2,
        6
      );
    }
  }

  public paint(canvas: Canvas, x: number, y: number, radius: number, color: string) {
    const ctx = canvas.getCtx();
    ctx.beginPath();
    shapeOutline(ctx, x, y, radius, this.sides, this.angle);

    const fill = canvas.tone(color);
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.strokeStyle = canvas.edge(fill);

    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.stroke();
  }
}
