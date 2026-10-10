import type {Canvas} from '@/world';

import {Vec2, Rect} from '@/types';

import {HealthBar} from '.';

export interface ShapeState {
  id: number;
  sides: number;
  pos: Vec2;
  vel: Vec2;
  angle: number;
  radius: number;
  color: string;
  health: number;
  maxHealth: number;
}
export class Shape implements ShapeState {
  id: number;
  sides: number;
  pos: Vec2;
  vel: Vec2;
  angle: number;
  radius: number;
  color: string;
  health: number;
  maxHealth: number;
  //
  tPos: Vec2;
  tAngle: number;
  angularVel: number;

  //
  public dying: boolean = false;
  healthBar: HealthBar;

  constructor(data: ShapeState) {
    this.id = data.id;
    this.pos = new Vec2(data.pos.x, data.pos.y);
    this.vel = new Vec2(data.vel.x, data.vel.y);
    this.angle = data.angle;
    this.radius = data.radius;
    this.color = data.color;
    this.health = data.health;
    this.maxHealth = data.maxHealth;
    this.sides = data.sides;
    //
    this.tPos = new Vec2(data.pos.x, data.pos.y);
    this.tAngle = data.angle;
    this.vel = new Vec2(0, 0);
    this.angularVel = 0;
    //
    this.healthBar = new HealthBar(data.health);
  }

  public partialUpdate(fresh: Partial<Shape>, tps: number) {
    if (fresh.vel !== undefined) this.vel = fresh.vel;
    if (fresh.pos !== undefined) this.tPos = fresh.pos;
    //
    if (fresh.angle !== undefined) {
      let angleDiff = fresh.angle - this.tAngle;
      while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
      while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
      this.angularVel = angleDiff * tps;
      this.tAngle = fresh.angle;
    }
    //
    if (fresh.radius !== undefined) this.radius = fresh.radius;
    if (fresh.color !== undefined) this.color = fresh.color;
    if (fresh.sides !== undefined) this.sides = fresh.sides;
    if (fresh.health !== undefined) this.health = fresh.health;
    if (fresh.maxHealth !== undefined) this.maxHealth = fresh.maxHealth;
  }

  private interpolate(dt: number, smoothing: number, angleSmoothing: number, bounds: Rect | null) {
    const predictedX = this.tPos.x + this.vel.x * dt;
    const predictedY = this.tPos.y + this.vel.y * dt;

    const factor = Math.min(1, smoothing * dt);
    this.pos.x += (predictedX - this.pos.x) * factor;
    this.pos.y += (predictedY - this.pos.y) * factor;

    if (bounds) {
      const clamped = bounds.clampCircle(this.pos, this.radius);
      this.pos.x = clamped.x;
      this.pos.y = clamped.y;
    }

    const predictedAngle = this.tAngle + this.angularVel * dt;
    let angleDiff = predictedAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;

    const angleFactor = Math.min(1, angleSmoothing * dt);
    this.angle += angleDiff * angleFactor;
  }

  public render(canvas: Canvas, hitTimer: number | undefined, bounds: Rect | null, dt: number, dm: boolean) {
    const ctx = canvas.getCtx();

    this.healthBar.update(dt, this.health, this.maxHealth);

    this.interpolate(dt, 8, 5, bounds);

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
    if (hitTimer !== undefined) {
      const flashIntensity = hitTimer / 0.2;
      color = canvas.blendTo(this.color, '#FF0000', flashIntensity * 0.7);
    }

    // if (dm) ctx.fillStyle = color;
    // else ctx.fillStyle = color;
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
