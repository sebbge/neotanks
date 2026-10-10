import type {Canvas} from '@/world';

import {Rect} from '@/types';

import {HealthBar, HEALTH_MAX} from '.';
import {NetEntity} from './NetEntity';

export class Shape extends NetEntity {
  public angle = 0;
  public health = HEALTH_MAX;
  public maxHealth = HEALTH_MAX;
  public hitTimer = 0;

  public dying: boolean = false;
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

  public render(canvas: Canvas, bounds: Rect | null, renderTick: number, dt: number, dm: boolean) {
    const ctx = canvas.getCtx();

    this.healthBar.update(dt, this.health, this.maxHealth);
    this.hitTimer = Math.max(0, this.hitTimer - dt);

    if (!this.dying) {
      this.advance(renderTick, dt);
      this.angle = this.track.angle(renderTick);
      if (bounds) {
        const clamped = bounds.clampCircle(this.pos, this.radius);
        this.pos.x = clamped.x;
        this.pos.y = clamped.y;
      }
    }

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();
    ctx.save();
    ctx.translate(screen.x, screen.y);
    ctx.rotate(this.angle);

    ctx.beginPath();
    const sides = this.sides;
    if (sides === 4) ctx.rect(-screenRadius, -screenRadius, screenRadius * 2, screenRadius * 2);
    else {
      const visualRadius = screenRadius * Math.SQRT2;
      for (let i = 0; i < sides; i++) {
        const angle = (i * Math.PI * 2) / sides - Math.PI / 2;
        const x = Math.cos(angle) * visualRadius;
        const y = Math.sin(angle) * visualRadius;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
    }

    let color = this.color;
    if (this.hitTimer > 0) {
      const flashIntensity = this.hitTimer / 0.2;
      color = canvas.blendTo(this.color, '#FF0000', flashIntensity * 0.7);
    }

    ctx.fillStyle = color;
    ctx.fill();

    if (dm) ctx.strokeStyle = canvas.darkenColor(color, 0.7);
    else ctx.strokeStyle = canvas.darkenColor(color);

    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.stroke();

    ctx.restore();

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
}
