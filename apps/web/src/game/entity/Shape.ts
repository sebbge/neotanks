import {Vec2} from '@/types';
import {Decode, Varint} from '@/protocol/tools';

import type {Canvas} from '@/engine';

import {HealthBar} from '.';

export class Shape {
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

  constructor(view: DataView, offset: number);
  constructor(data: {
    id: number;
    pos: Vec2;
    angle: number;
    radius: number;
    color: string;
    health: number;
    maxHealth: number;
    sides: number;
  });
  constructor(
    arg1:
      | DataView
      | {
          id: number;
          pos: Vec2;
          angle: number;
          radius: number;
          color: string;
          health: number;
          maxHealth: number;
          sides: number;
        },
    arg2?: number
  ) {
    if (arg1 instanceof DataView) {
      const view = arg1;
      let offset = arg2 ?? 0;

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

    const data = arg1;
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

  public interpolate(dt: number) {
    this.pos.x += (this.tPos.x - this.pos.x) * Math.min(1, dt * 15);
    this.pos.y += (this.tPos.y - this.pos.y) * Math.min(1, dt * 15);

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * Math.min(1, dt * 15);
  }
}
