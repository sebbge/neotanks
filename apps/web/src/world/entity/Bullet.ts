import type {Canvas} from '@/world';

import {Vec2, Rect} from '@/types';

interface BulletState {
  id: number;
  ownerId: number;
  pos: Vec2;
  vel: Vec2;
  radius: number;
  color: string;
  sides: number;
}
export class Bullet implements BulletState {
  id: number;
  ownerId: number;
  pos: Vec2;
  vel: Vec2;
  radius: number;
  color: string;
  sides: number;
  //
  tPos: Vec2;

  constructor(data: BulletState) {
    this.id = data.id;
    this.ownerId = data.ownerId;
    this.pos = new Vec2(data.pos.x, data.pos.y);
    this.radius = data.radius;
    this.color = data.color;
    this.sides = data.sides;
    //
    this.tPos = new Vec2(data.pos.x, data.pos.y);
    this.vel = new Vec2(0, 0);
  }

  public partialUpdate(fresh: Partial<Bullet>) {
    if (fresh.vel !== undefined) this.vel = fresh.vel;
    if (fresh.pos !== undefined) this.tPos = fresh.pos;
    //
    if (fresh.radius !== undefined) this.radius = fresh.radius;
    if (fresh.color !== undefined) this.color = fresh.color;
    if (fresh.sides !== undefined) this.sides = fresh.sides;
    if (fresh.ownerId !== undefined) this.ownerId = fresh.ownerId;
  }

  private interpolate(dt: number, smoothing: number) {
    const predictedX = this.tPos.x + this.vel.x * dt;
    const predictedY = this.tPos.y + this.vel.y * dt;

    const factor = Math.min(1, smoothing * dt);
    this.pos.x += (predictedX - this.pos.x) * factor;
    this.pos.y += (predictedY - this.pos.y) * factor;
  }

  public render(canvas: Canvas, dt: number) {
    const ctx = canvas.getCtx();

    this.interpolate(dt, 9);

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();

    ctx.beginPath();
    ctx.arc(screen.x, screen.y, screenRadius, 0, Math.PI * 2);
    ctx.fillStyle = this.color;
    ctx.fill();
    ctx.strokeStyle = canvas.darkenColor(this.color);
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.stroke();
  }
}
