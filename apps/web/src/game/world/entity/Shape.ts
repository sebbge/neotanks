import {Vec2} from '@/types';
import {Decode, Varint} from '@/controller/protocol/tools';

import type {Canvas, Camera} from '@/game/world';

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

  //
  healthBar: HealthBar;

  readonly endOffset: number;
  constructor(arg: DataView | ShapeState, start_offset?: number) {
    if (arg instanceof DataView) {
      const view = arg;
      let offset = start_offset ?? 0;

      const idRes = Varint.readU32(view, offset);
      const id = idRes.value;
      offset = idRes.offset;

      const xRes = Decode.posVi(view, offset);
      const x = xRes.value;
      offset = xRes.offset;
      const yRes = Decode.posVi(view, offset);
      const y = yRes.value;
      offset = yRes.offset;

      const angleRes = Decode.angleU16(view, offset);
      const angle = angleRes.value;
      offset = angleRes.offset;

      const colorRes = Decode.colorU32(view, offset);
      const color = colorRes.value;
      offset = colorRes.offset;

      const health = view.getFloat32(offset, true);
      offset += 4;
      const maxHealth = view.getFloat32(offset, true);
      offset += 4;
      const radius = view.getFloat32(offset, true);
      offset += 4;
      const sides = view.getUint8(offset);
      offset += 1;
      //

      this.id = id;
      this.pos = new Vec2(x, y);
      this.angle = angle;
      this.radius = radius;
      this.color = color;
      this.health = health;
      this.maxHealth = maxHealth;
      this.sides = sides;
      //
      this.tPos = new Vec2(x, y);
      this.tAngle = angle;
      //
      this.healthBar = new HealthBar(health);

      this.endOffset = offset;
      return;
    }

    const data = arg;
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

    this.endOffset = 0;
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

  private interpolate(dt: number) {
    this.pos.x += (this.tPos.x - this.pos.x) * Math.min(1, dt * 15);
    this.pos.y += (this.tPos.y - this.pos.y) * Math.min(1, dt * 15);

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * Math.min(1, dt * 15);
  }

  public render(canvas: Canvas, hitTimer: number | undefined, dt: number) {
    const ctx = canvas.getCtx();

    this.healthBar.update(dt, this.health, this.maxHealth);

    this.interpolate(dt);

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

    if (hitTimer !== undefined) {
      const flashIntensity = hitTimer / 0.2;
      ctx.fillStyle = canvas.blendTo(this.color, '#FF0000', flashIntensity * 0.7);
    } else {
      ctx.fillStyle = this.color;
    }
    ctx.fill();
    ctx.strokeStyle = canvas.darkenColor(this.color);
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
