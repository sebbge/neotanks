import {Vec2} from '@/types';
import {Decode, Varint} from '@/controller/protocol/tools';

import type {Canvas, Camera} from '@/game/world';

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

  readonly endOffset: number;
  constructor(arg: DataView | BulletState, start_offset?: number) {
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

      const radius = view.getFloat32(offset, true);
      offset += 4;
      const sides = view.getUint8(offset);
      offset += 1;
      const ownerRes = Varint.readU32(view, offset);
      const ownerId = ownerRes.value;
      offset = ownerRes.offset;
      //

      this.id = id;
      this.ownerId = ownerId;
      this.pos = new Vec2(x, y);
      this.radius = radius;
      this.color = color;
      this.angle = angle;
      this.sides = sides;
      //
      this.tPos = new Vec2(x, y);
      this.tAngle = angle;

      this.endOffset = offset;
      return;
    }

    const data = arg;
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

    this.endOffset = 0;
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

  private interpolate(dt: number) {
    this.pos.x += (this.tPos.x - this.pos.x) * Math.min(1, dt * 15);
    this.pos.y += (this.tPos.y - this.pos.y) * Math.min(1, dt * 15);

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * Math.min(1, dt * 15);
  }

  public render(canvas: Canvas, dt: number) {
    const ctx = canvas.getCtx();

    this.interpolate(dt);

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
