import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world';

import {Vec2, Rect} from '@/types';

import {HealthBar} from '.';

export interface TankStat {
  value: number;
  max: number;
}

export interface TankState {
  id: number;
  kindId: number;
  pos: Vec2;
  vel: Vec2;
  angle: number;
  radius: number;
  fov: number;
  recoils: number[];
  health: number;
  maxHealth: number;
  level: number;
  xp: number;
  statPoints: number;
  stats: TankStat[];
  color: string;
  name: string;
  sides: number;
}
export class Tank implements TankState {
  id: number;
  kindId: number;
  pos: Vec2;
  vel: Vec2;
  angle: number;
  radius: number;
  fov: number;
  recoils: number[];
  health: number;
  maxHealth: number;
  level: number;
  xp: number;
  statPoints: number;
  stats: TankStat[];
  color: string;
  name: string;
  sides: number;
  //
  tPos: Vec2;
  tAngle: number;
  tRecoils: number[];

  //
  public dying: boolean = false;
  healthBar: HealthBar;

  constructor(data: TankState) {
    this.id = data.id;
    this.kindId = data.kindId;
    this.pos = new Vec2(data.pos.x, data.pos.y);
    this.vel = new Vec2(data.vel.x, data.vel.y);
    this.angle = data.angle;
    this.radius = data.radius;
    this.fov = data.fov;
    this.recoils = [...data.recoils];
    this.health = data.health;
    this.maxHealth = data.maxHealth;
    this.level = data.level;
    this.xp = data.xp;
    this.statPoints = data.statPoints;
    this.stats = [...data.stats];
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

  public partialUpdate(fresh: Partial<Tank>) {
    if (fresh.vel !== undefined) this.vel = fresh.vel;
    if (fresh.pos !== undefined) this.tPos = fresh.pos;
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
    if (fresh.stats !== undefined) this.stats = [...fresh.stats];
    if (fresh.color !== undefined) this.color = fresh.color;
    if (fresh.sides !== undefined) this.sides = fresh.sides;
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

    for (let i = 0; i < this.recoils.length && i < this.tRecoils.length; i++) {
      this.recoils[i]! += (this.tRecoils[i]! - this.recoils[i]!) * factor;
    }

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * Math.min(1, angleSmoothing * dt);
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
      const half = radius / Math.SQRT2;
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

  public render(canvas: Canvas, def: Protocol.TankDef, hitTimer: number | undefined, bounds: Rect | null, dt: number) {
    const ctx = canvas.getCtx();
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    this.healthBar.update(dt, this.health, this.maxHealth);

    this.interpolate(dt, 7, 24, bounds);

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

    canvas.drawText(ctx, this.name, screen.x, screen.y + screenRadius + 15, 12, 2, {
      fontWeight: 'normal',
      fontFamily: 'Fredoka, Arial',
    });
  }
}
