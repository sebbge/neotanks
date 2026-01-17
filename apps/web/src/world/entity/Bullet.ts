import type {Canvas} from '@/world';

import {Vec2} from '@/types';

interface BulletState {
  id: number;
  ownerId: number;
  pos: Vec2;
  angle: number;
  radius: number;
  color: string;
  sides: number;
}
export class Bullet implements BulletState {
  id: number;
  ownerId: number;
  pos: Vec2;
  angle: number;
  radius: number;
  color: string;
  sides: number;
  //
  tPos: Vec2;
  tAngle: number;
  public getVel(): Vec2 {
    const strength = 8;
    return new Vec2((this.tPos.x - this.pos.x) * strength, (this.tPos.y - this.pos.y) * strength);
  }

  constructor(data: BulletState) {
    this.id = data.id;
    this.ownerId = data.ownerId;
    this.pos = new Vec2(data.pos.x, data.pos.y);
    this.angle = data.angle;
    this.radius = data.radius;
    this.color = data.color;
    this.sides = data.sides;
    //
    this.tPos = new Vec2(data.pos.x, data.pos.y);
    this.tAngle = data.angle;
  }

  public update(fresh: Bullet) {
    this.tPos = fresh.pos;
    this.tAngle = fresh.angle;
    //
    this.radius = fresh.radius;
    this.color = fresh.color;
    this.sides = fresh.sides;
  }

  public partialUpdate(fresh: Partial<Bullet>) {
    if (fresh.pos) this.tPos = fresh.pos;
    if (fresh.angle) this.tAngle = fresh.angle;
    //
    if (fresh.radius !== undefined) this.radius = fresh.radius;
    if (fresh.color !== undefined) this.color = fresh.color;
    if (fresh.sides !== undefined) this.sides = fresh.sides;
    if (fresh.ownerId !== undefined) this.ownerId = fresh.ownerId;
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

  public render(canvas: Canvas, dt: number) {
    const ctx = canvas.getCtx();

    this.interpolate(dt, 9, 5);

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
