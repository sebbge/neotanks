import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world';

import {Vec2} from '@/types';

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
  public getVel(): Vec2 {
    const strength = 8;
    return new Vec2((this.tPos.x - this.pos.x) * strength, (this.tPos.y - this.pos.y) * strength);
  }

  //
  public dying: boolean = false;
  healthBar: HealthBar;

  constructor(data: TankState) {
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

  private interpolate(dt: number, strength: number, angleStrength: number) {
    const factor = Math.min(1, dt * strength);
    const angleFactor = Math.min(1, dt * angleStrength);

    this.pos.x += (this.tPos.x - this.pos.x) * factor;
    this.pos.y += (this.tPos.y - this.pos.y) * factor;

    for (let i = 0; i < this.recoils.length && i < this.tRecoils.length; i++) {
      this.recoils[i]! += (this.tRecoils[i]! - this.recoils[i]!) * factor;
    }

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * angleFactor;
  }

  public static draw(
    ctx: CanvasRenderingContext2D,
    def: Protocol.TankDef,
    x: number,
    y: number,
    radius: number,
    angle: number,
    color: string,
    recoils?: number[],
    darkenColor?: (c: string) => string
  ) {
    if (!darkenColor) darkenColor = (c) => c;

    ctx.save();
    ctx.translate(x, y);

    // cannons
    ctx.fillStyle = '#999999';
    ctx.strokeStyle = '#777777';

    const cannons = def.cannons.length ? def.cannons : null;
    if (cannons) {
      for (let i = 0; i < cannons.length; i++) {
        const c = cannons[i];
        if (!c) continue;
        const recoilOffset = (recoils?.[i] ?? 0) * radius * c.retract;

        const polyRadius = c.bbox.radius * (radius / def.bbox.radius);
        const verts = c.bbox.vertices;

        ctx.save();
        ctx.rotate(angle + c.angleOffset);

        ctx.translate(c.dist.x * radius, c.dist.y * radius);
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
    ctx.rotate(angle);
    ctx.beginPath();

    if (def.bbox.sides === 0) ctx.arc(0, 0, radius, 0, Math.PI * 2);
    else if (def.bbox.sides === 4) {
      const half = radius * 0.8;
      ctx.rect(-half, -half, half * 2, half * 2);
    } else {
      for (let i = 0; i < def.bbox.sides; i++) {
        const angle = (i * Math.PI * 2) / def.bbox.sides - Math.PI / 2;
        const x = Math.cos(angle) * radius;
        const y = Math.sin(angle) * radius;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
    }

    ctx.fillStyle = color;
    ctx.fill();
    ctx.strokeStyle = darkenColor(color);
    ctx.stroke();
    ctx.restore();

    ctx.restore();
  }

  public render(canvas: Canvas, def: Protocol.TankDef, dt: number, hitTimer?: number) {
    const ctx = canvas.getCtx();
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    this.healthBar.update(dt, this.health, this.maxHealth);

    this.interpolate(dt, 7, 24);

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();

    let color = this.color;
    if (hitTimer !== undefined) {
      const flashIntensity = hitTimer / 0.2;
      color = canvas.blendTo(this.color, '#FF0000', flashIntensity * 0.7);
    }

    Tank.draw(ctx, def, screen.x, screen.y, screenRadius, this.angle, color, this.recoils, (c) =>
      canvas.darkenColor(c)
    );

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
