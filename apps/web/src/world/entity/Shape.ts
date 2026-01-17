import type {Canvas} from '@/world';

import {Vec2} from '@/types';

import {HealthBar} from '.';

export interface ShapeState {
  id: number;
  sides: number;
  pos: Vec2;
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
  angle: number;
  radius: number;
  color: string;
  health: number;
  maxHealth: number;
  //
  tPos: Vec2;
  tAngle: number;
  public getVel(): Vec2 {
    const strength = 8;
    return new Vec2((this.tPos.x - this.pos.x) * strength, (this.tPos.y - this.pos.y) * strength);
  }

  //
  public dying: boolean = false;
  healthBar: HealthBar;

  constructor(data: ShapeState) {
    this.id = data.id;
    this.pos = new Vec2(data.pos.x, data.pos.y);
    this.angle = data.angle;
    this.radius = data.radius;
    this.color = data.color;
    this.health = data.health;
    this.maxHealth = data.maxHealth;
    this.sides = data.sides;
    //
    this.tPos = new Vec2(data.pos.x, data.pos.y);
    this.tAngle = data.angle;
    //
    this.healthBar = new HealthBar(data.health);
  }

  public update(fresh: Shape) {
    this.tPos = fresh.pos;
    this.tAngle = fresh.angle;
    //
    this.sides = fresh.sides;
    this.radius = fresh.radius;
    this.color = fresh.color;
    this.health = fresh.health;
    this.maxHealth = fresh.maxHealth;
  }

  public partialUpdate(fresh: Partial<Shape>) {
    if (fresh.pos) this.tPos = fresh.pos;
    if (fresh.angle !== undefined) this.tAngle = fresh.angle;
    //
    if (fresh.radius !== undefined) this.radius = fresh.radius;
    if (fresh.color !== undefined) this.color = fresh.color;
    if (fresh.sides !== undefined) this.sides = fresh.sides;
    if (fresh.health !== undefined) this.health = fresh.health;
    if (fresh.maxHealth !== undefined) this.maxHealth = fresh.maxHealth;
  }

  private interpolate(dt: number, strength: number, angleStrength: number) {
    const factor = Math.min(1, dt * strength);
    const angleFactor = Math.min(1, dt * angleStrength);

    this.pos.x += (this.tPos.x - this.pos.x) * factor;
    this.pos.y += (this.tPos.y - this.pos.y) * factor;

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * angleFactor;
  }

  public render(canvas: Canvas, hitTimer: number | undefined, dt: number) {
    const ctx = canvas.getCtx();

    this.healthBar.update(dt, this.health, this.maxHealth);

    this.interpolate(dt, 8, 5);

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();
    ctx.save();
    ctx.translate(screen.x, screen.y);
    ctx.rotate(this.angle);

    ctx.beginPath();
    const sides = this.sides;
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

    let color = this.color;
    if (hitTimer !== undefined) {
      const flashIntensity = hitTimer / 0.2;
      color = canvas.blendTo(this.color, '#FF0000', flashIntensity * 0.7);
    }

    ctx.fillStyle = color;
    ctx.fill();
    ctx.strokeStyle = canvas.darkenColor(color);
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.stroke();

    ctx.restore();

    if (this.health < this.maxHealth) {
      this.healthBar.render(
        canvas,
        this.health,
        this.maxHealth,
        screen.x,
        screen.y + screenRadius + 8,
        screenRadius * 1.8,
        6
      );
    }
  }
}
