import {Vec2} from '@/types';
import {Decode, Varint} from '@/controller/protocol/tools';
import type {Input} from '@/controller/protocol/output';

import type {Canvas} from '@/game/world';

import {HealthBar} from '.';
import type {TankDef} from '@/controller/protocol';
import type {Inputs} from '@/game/inputs';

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
      this.healthBar = new HealthBar(this.health);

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

  private interpolate(dt: number) {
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

  public render(canvas: Canvas, def: TankDef, dt: number) {
    const ctx = canvas.getCtx();
    ctx.fillStyle = '#999999';
    ctx.strokeStyle = '#777777';
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    this.healthBar.update(dt, this.health, this.maxHealth);

    this.interpolate(dt);

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();
    ctx.save();
    ctx.translate(screen.x, screen.y);

    const cannons = def.cannons.length ? def.cannons : null;
    if (cannons) {
      for (let i = 0; i < cannons.length; i++) {
        const c = cannons[i];
        if (!c) continue;
        const recoilOffset = (this.recoils[i] ?? 0) * screenRadius * c.retract;

        const polyRadius = c.bbox.radius * canvas.camera.getScale();
        const verts = c.bbox.vertices;

        ctx.save();
        ctx.rotate(this.angle + c.angleOffset);
        ctx.translate(c.dist.x * screenRadius, c.dist.y * screenRadius);
        ctx.translate(-recoilOffset, 0);

        if (verts.length >= 3) {
          ctx.beginPath();
          for (let vi = 0; vi < verts.length; vi++) {
            const v = verts[vi]!;
            const x = v.x * polyRadius;
            const y = v.y * polyRadius;
            if (vi === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.closePath();
          ctx.fill();
          ctx.stroke();
        }
        ctx.restore();
      }
    }

    // tank body

    ctx.save();
    ctx.rotate(this.angle);
    ctx.beginPath();

    if (def.bbox.sides === 0) ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
    else if (def.bbox.sides === 4) {
      const half = screenRadius * 0.8;
      ctx.rect(-half, -half, half * 2, half * 2);
    } else {
      for (let i = 0; i < def.bbox.sides; i++) {
        const angle = (i * Math.PI * 2) / def.bbox.sides - Math.PI / 2;
        const x = Math.cos(angle) * screenRadius;
        const y = Math.sin(angle) * screenRadius;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
    }

    ctx.fillStyle = this.color;
    ctx.fill();
    ctx.strokeStyle = canvas.darkenColor(this.color);
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.stroke();
    ctx.restore();

    ctx.restore();

    if (this.health < this.maxHealth) {
      this.healthBar.render(
        canvas,
        this.health,
        this.maxHealth,
        screen.x,
        screen.y + screenRadius + 8,
        screenRadius * 2.4,
        6
      );
    }

    canvas.drawText(ctx, this.name, screen.x, screen.y + screenRadius + 15, 12, 2, {fontWeight: 'normal'});
  }
}

import type {Death} from '@/controller/protocol/input';
export class LocalPlayer {
  private playerId: number | null = null;
  public tank: Tank | null | undefined;
  public death: Death | null = null;
  constructor(private inputs: Inputs) {}

  public set(playerId: number) {
    this.playerId = playerId;
  }

  public setDeath(death: Death) {
    if (!this.tank) return;
    if (death.victimId === this.tank.id) {
      this.death = death;
      this.playerId = null;
      this.tank = null;
    }
  }

  public retrieve(getTank: (id: number) => Tank | undefined) {
    if (!this.playerId) return;
    if (this.tank && this.tank.id === this.playerId) return;
    this.tank = getTank(this.playerId);
  }

  public buildInput(canvas: Canvas): Input | null {
    if (!this.tank) return null;

    let moveX = 0;
    let moveY = 0;
    if (this.inputs.keys.has('KeyW') || this.inputs.keys.has('ArrowUp')) moveY -= 1;
    if (this.inputs.keys.has('KeyS') || this.inputs.keys.has('ArrowDown')) moveY += 1;
    if (this.inputs.keys.has('KeyA') || this.inputs.keys.has('ArrowLeft')) moveX -= 1;
    if (this.inputs.keys.has('KeyD') || this.inputs.keys.has('ArrowRight')) moveX += 1;

    const worldPos = canvas.camera.screenToWorld(this.inputs.mousePos.x, this.inputs.mousePos.y);
    const targetAngle = Math.atan2(worldPos.y - this.tank.pos.y, worldPos.x - this.tank.pos.x);

    this.tank.tAngle = targetAngle;

    return {
      x: moveX,
      y: moveY,
      angle: targetAngle,
      shooting: this.inputs.leftClick,
    };
  }
}
