import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world';

import {Rect} from '@/types';

import {HealthBar, HEALTH_MAX} from '.';
import {paintColor} from '@/world/palette';

import {NetEntity} from './NetEntity';
import {outline} from './outline';

const RECOIL_RETURN_SECS = 0.3;
const ANGLE_SMOOTHING = 24;
const NAME_SIZE = 0.48;
const NAME_OUTLINE = 0.16;
const CANNON_FILL = '#999999';
const CANNON_STROKE = '#777777';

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
  public kills = 0;
  public stats: TankStat[] = [];
  public fov = 0.55;
  public isSelf = false;
  public team: number | null = null;
  public vitals: Protocol.Packet.Input.Vitals | null = null;
  public radar: [number, number][] = [];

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

  public setModel(kindId: number, paint: Protocol.Paint) {
    if (kindId !== this.kindId) this.recoils = [];
    this.kindId = kindId;
    this.setPaint(paint);
  }

  public setPaint(paint: Protocol.Paint) {
    this.color = paintColor(paint);
    this.team = paint.kind === 'team' ? paint.team : null;
  }

  private animate(renderTick: number, dt: number, bounds: Rect | null) {
    this.advance(renderTick, dt);
    if (bounds) {
      const clamped = bounds.clampCircle(this.pos, this.radius);
      this.pos.x = clamped.x;
      this.pos.y = clamped.y;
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
    darkenColor?: (c: string) => string,
    tone: (c: string) => string = (c) => c
  ) {
    if (!darkenColor) darkenColor = (c) => c;

    ctx.save();
    ctx.translate(x, y);

    // cannons
    ctx.fillStyle = tone(CANNON_FILL);
    ctx.strokeStyle = tone(CANNON_STROKE);

    const cannons = def.cannons.length ? def.cannons : null;
    if (cannons) {
      for (let i = 0; i < cannons.length; i++) {
        const c = cannons[i];
        if (!c) continue;
        const recoilOffset = (recoils?.[i] ?? 0) * radius * c.retract;

        const scale = radius / def.bbox.radius;

        ctx.save();
        ctx.rotate(angle + c.angleOffset);

        ctx.translate(c.dist.x * radius, c.dist.y * radius);
        ctx.translate(-recoilOffset, 0);

        Tank.polygon(ctx, c.bbox.vertices, c.bbox.radius * scale);
        for (const part of c.parts) {
          ctx.save();
          ctx.translate(part.offset.x * radius, part.offset.y * radius);
          Tank.polygon(ctx, part.bbox.vertices, part.bbox.radius * scale);
          ctx.restore();
        }
        ctx.restore();
      }
    }

    // tank body
    ctx.save();
    ctx.rotate(angle);
    ctx.beginPath();

    Tank.body(ctx, def.bbox, radius);

    const fill = tone(color);
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.strokeStyle = darkenColor(fill);
    ctx.stroke();
    ctx.restore();

    ctx.restore();
  }

  private static polygon(ctx: CanvasRenderingContext2D, vertices: {x: number; y: number}[], scale: number) {
    if (vertices.length < 3) return;
    ctx.beginPath();
    vertices.forEach((v, i) => {
      if (i === 0) ctx.moveTo(v.x * scale, v.y * scale);
      else ctx.lineTo(v.x * scale, v.y * scale);
    });
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
  }

  private static body(ctx: CanvasRenderingContext2D, bbox: Protocol.RPoly, radius: number) {
    if (bbox.sides === 0) ctx.arc(0, 0, radius, 0, Math.PI * 2);
    else outline(ctx, 0, 0, radius, bbox.sides, bbox.angle, bbox.star);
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

    Tank.draw(
      ctx,
      def,
      screen.x,
      screen.y,
      screenRadius,
      this.angle,
      color,
      this.recoils,
      (c) => canvas.edge(c),
      (c) => canvas.tone(c)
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

    const nameSize = screenRadius * NAME_SIZE;
    canvas.drawText(ctx, this.name, screen.x, screen.y - screenRadius - nameSize, nameSize, nameSize * NAME_OUTLINE, {
      fontWeight: 'normal',
      fontFamily: 'Fredoka, Arial',
    });
  }
}
