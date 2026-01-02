import {Vec2} from '@/types';
import {Decode, Varint} from '@/protocol/tools';

import type {Canvas} from '@/engine';

import {HealthBar} from '.';

export interface TankState {
  id: number;
  kindId: number;
  pos: Vec2;
  angle: number;
  radius: number;
  fov: number;
  recoils: number[];
  health: number;
  maxHealth: number;
  level: number;
  xp: number;
  statPoints: number;
  color: string;
  name: string;
  sides: number;
}
export class Tank implements TankState {
  id: number;
  kindId: number;
  pos: Vec2;
  angle: number;
  radius: number;
  fov: number;
  recoils: number[];
  health: number;
  maxHealth: number;
  level: number;
  xp: number;
  statPoints: number;
  color: string;
  name: string;
  sides: number;
  //
  tPos: Vec2;
  tAngle: number;
  tRecoils: number[];

  //
  healthBar: HealthBar;

  readonly endOffset: number;
  constructor(arg: DataView | TankState, start_offset?: number) {
    if (arg instanceof DataView) {
      const view = arg;
      let offset = start_offset ?? 0;

      const idRes = Varint.readU32(view, offset);
      const id = idRes.value;
      offset = idRes.offset;
      const kindId = view.getUint16(offset, true);
      offset += 2;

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
      const fov = view.getFloat32(offset, true);
      offset += 4;
      const recoilsCount = view.getUint8(offset);
      offset += 1;
      const recoils: number[] = [];
      for (let i = 0; i < recoilsCount; i++) {
        recoils.push(view.getFloat32(offset, true));
        offset += 4;
      }
      const level = view.getUint8(offset);
      offset += 1;
      const xpRes = Varint.readU32(view, offset);
      const xp = xpRes.value;
      offset = xpRes.offset;
      const statPoints = view.getUint8(offset);
      offset += 1;
      //

      this.id = id;
      this.kindId = kindId;
      this.pos = new Vec2(x, y);
      this.angle = angle;
      this.radius = radius;
      this.fov = fov;
      this.recoils = recoils;
      this.health = health;
      this.maxHealth = maxHealth;
      this.level = level;
      this.xp = xp;
      this.statPoints = statPoints;
      this.color = color;
      this.name = '';
      this.sides = sides;
      //
      this.tPos = new Vec2(x, y);
      this.tAngle = angle;
      this.tRecoils = [...recoils];
      //
      this.healthBar = new HealthBar(health);

      this.endOffset = offset;
      return;
    }

    const data = arg;

    this.id = data.id;
    this.kindId = data.kindId;
    this.pos = new Vec2(data.pos.x, data.pos.y);
    this.angle = data.angle;
    this.radius = data.radius;
    this.fov = data.fov;
    this.recoils = [...data.recoils];
    this.health = data.health;
    this.maxHealth = data.maxHealth;
    this.level = data.level;
    this.xp = data.xp;
    this.statPoints = data.statPoints;
    this.color = data.color;
    this.name = '';
    this.sides = data.sides;
    //
    this.tPos = new Vec2(data.pos.x, data.pos.y);
    this.tAngle = data.angle;
    this.tRecoils = [...data.recoils];
    //
    this.healthBar = new HealthBar(data.health);

    this.endOffset = 0;
  }

  public update(fresh: Tank) {
    this.tPos = fresh.pos;
    this.tAngle = fresh.angle;
    //
    this.kindId = fresh.kindId;
    this.radius = fresh.radius;
    this.tRecoils = [...fresh.recoils];
    this.health = fresh.health;
    this.maxHealth = fresh.maxHealth;
    this.level = fresh.level;
    this.xp = fresh.xp;
    this.statPoints = fresh.statPoints;
    this.color = fresh.color;
    this.sides = fresh.sides;
  }

  public partialUpdate(fresh: Partial<Tank>) {
    if (fresh.pos) this.tPos = fresh.pos;
    if (fresh.angle !== undefined) this.tAngle = fresh.angle;
    if (fresh.recoils !== undefined) this.tRecoils = [...fresh.recoils];
    //
    if (fresh.kindId !== undefined) this.kindId = fresh.kindId;
    if (fresh.radius !== undefined) this.radius = fresh.radius;
    if (fresh.fov !== undefined) this.fov = fresh.fov;
    if (fresh.health !== undefined) this.health = fresh.health;
    if (fresh.maxHealth !== undefined) this.maxHealth = fresh.maxHealth;
    if (fresh.level !== undefined) this.level = fresh.level;
    if (fresh.xp !== undefined) this.xp = fresh.xp;
    if (fresh.statPoints !== undefined) this.statPoints = fresh.statPoints;
    if (fresh.color !== undefined) this.color = fresh.color;
    if (fresh.sides !== undefined) this.sides = fresh.sides;
  }

  public interpolate(dt: number) {
    this.pos.x += (this.tPos.x - this.pos.x) * Math.min(1, dt * 15);
    this.pos.y += (this.tPos.y - this.pos.y) * Math.min(1, dt * 15);

    for (let i = 0; i < this.recoils.length && i < this.tRecoils.length; i++) {
      this.recoils[i]! += (this.tRecoils[i]! - this.recoils[i]!) * Math.min(1, dt * 15);
    }

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * Math.min(1, dt * 15);
  }
}
