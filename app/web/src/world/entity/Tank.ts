import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world';

import {Rect} from '@/types';

import {HealthBar, HEALTH_MAX} from '.';
import {NetEntity} from './NetEntity';

const RECOIL_RETURN_SECS = 0.3;
const ANGLE_SMOOTHING = 24;

export interface TankStat {
  value: number;
  max: number;
}

export class Tank extends NetEntity {
  public radius = 0;
  public level = 1;
  public health = HEALTH_MAX;
  public maxHealth = HEALTH_MAX;
  public angle = 0;
  public tAngle = 0;
  public recoils: number[] = [];
  public hitTimer = 0;

  public xp = 0;
  public statPoints = 0;
  public stats: TankStat[] = [];
  public fov = 0.55;
  public isSelf = false;

  public dying: boolean = false;
  public healthBar: HealthBar = new HealthBar(HEALTH_MAX);

  constructor(
    slot: number,
    tick: number,
    public kindId: number,
    public color: string,
    public name: string
  ) {
    super(slot, tick);
  }

  public override endMotion(renderTick: number, spawn: boolean) {
    super.endMotion(renderTick, spawn);
    if (!this.isSelf) this.tAngle = this.track.angle(renderTick);
    if (spawn) this.angle = this.tAngle;
  }

  public setHealth(health: number) {
    if (health < this.health) this.hitTimer = 0.2;
    this.health = health;
  }

  public fire(mask: number) {
    for (let i = 0; i < 32; i++) {
      if (mask & (1 << i)) this.recoils[i] = 1;
    }
  }

  public setLevel(level: number, radius: number) {
    this.level = level;
    this.radius = radius;
  }

  public setModel(kindId: number) {
    this.kindId = kindId;
    this.recoils = [];
  }

  private animate(renderTick: number, dt: number, bounds: Rect | null) {
    if (!this.dying) {
      this.advance(renderTick, dt);
      if (bounds) {
        const clamped = bounds.clampCircle(this.pos, this.radius);
        this.pos.x = clamped.x;
        this.pos.y = clamped.y;
      }
    }

    for (let i = 0; i < this.recoils.length; i++) {
      this.recoils[i] = Math.max(0, (this.recoils[i] ?? 0) - dt / RECOIL_RETURN_SECS);
    }

    let angleDiff = this.tAngle - this.angle;
    while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
    while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
    this.angle += angleDiff * Math.min(1, ANGLE_SMOOTHING * dt);

    this.hitTimer = Math.max(0, this.hitTimer - dt);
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

  public render(canvas: Canvas, def: Protocol.TankDef, bounds: Rect | null, renderTick: number, dt: number) {
    const ctx = canvas.getCtx();
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    this.healthBar.update(dt, this.health, this.maxHealth);

    this.animate(renderTick, dt, bounds);

    const screen = canvas.camera.worldToScreen(this.pos);
    const screenRadius = this.radius * canvas.camera.getScale();

    let color = this.color;
    if (this.hitTimer > 0) {
      const flashIntensity = this.hitTimer / 0.2;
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
