import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world';

import {Rect} from '@/types';

import {HealthBar, HEALTH_MAX} from '.';
import {paintColor} from '@/world/palette';

import {NetEntity} from './NetEntity';
import {ANGLE_TO_RAD} from './Track';
import {outline} from './outline';

const RECOIL_RETURN_SECS = 0.3;
const ANGLE_SMOOTHING = 24;
const NAME_SIZE = 0.48;
const TOUCH_NAME_SIZE = 14;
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
  public turrets: number[] = [];
  private turretQ: number[] = [];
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
  public leader: {x: number; y: number} | null = null;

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

  public turn(deltas: number[]) {
    for (let i = 0; i < deltas.length; i++) {
      const q = ((this.turretQ[i] ?? 0) + (deltas[i] ?? 0)) & 0xffff;
      this.turretQ[i] = q;
      this.turrets[i] ??= q * ANGLE_TO_RAD;
    }
  }

  public setLevel(level: number, radius: number) {
    this.level = level;
    this.radius = radius;
  }

  public setModel(kindId: number, paint: Protocol.Paint) {
    if (kindId !== this.kindId) {
      this.recoils = [];
      this.turrets = [];
      this.turretQ = [];
    }
    this.kindId = kindId;
    this.setPaint(paint);
  }

  public setPaint(paint: Protocol.Paint) {
    this.color = paintColor(paint);
    this.team = paint.kind === 'team' ? paint.team : null;
  }

  public animate(renderTick: number, dt: number, bounds: Rect | null) {
    this.advance(renderTick, dt);
    if (bounds) {
      const clamped = bounds.clampCircle(this.pos, this.radius);
      this.pos.x = clamped.x;
      this.pos.y = clamped.y;
    }

    for (let i = 0; i < this.recoils.length; i++) {
      this.recoils[i] = Math.max(0, (this.recoils[i] ?? 0) - dt / RECOIL_RETURN_SECS);
    }

    this.angle = Tank.approach(this.angle, this.tAngle, dt);
    for (let i = 0; i < this.turretQ.length; i++) {
      this.turrets[i] = Tank.approach(this.turrets[i] ?? 0, (this.turretQ[i] ?? 0) * ANGLE_TO_RAD, dt);
    }

    this.hitTimer = Math.max(0, this.hitTimer - dt);
  }

  private static approach(from: number, to: number, dt: number) {
    let diff = to - from;
    while (diff > Math.PI) diff -= Math.PI * 2;
    while (diff < -Math.PI) diff += Math.PI * 2;
    return from + diff * Math.min(1, ANGLE_SMOOTHING * dt);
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
    tone: (c: string) => string = (c) => c,
    turrets?: number[]
  ) {
    if (!darkenColor) darkenColor = (c) => c;

    ctx.save();
    ctx.translate(x, y);

    const scale = radius / def.bbox.radius;
    const cannonPaint = () => {
      ctx.fillStyle = tone(CANNON_FILL);
      ctx.strokeStyle = tone(CANNON_STROKE);
    };
    const mounted = (turret: number | null) => {
      for (let i = 0; i < def.cannons.length; i++) {
        const c = def.cannons[i];
        if (c && c.turret === turret) Tank.cannon(ctx, c, radius, scale, recoils?.[i] ?? 0);
      }
    };

    // cannons
    cannonPaint();
    ctx.save();
    ctx.rotate(angle);
    mounted(null);
    ctx.restore();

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

    def.turrets.forEach((t, ti) => {
      ctx.save();
      ctx.rotate(angle);
      ctx.translate(t.offset.x * radius, t.offset.y * radius);
      ctx.rotate((turrets?.[ti] ?? angle + Math.atan2(t.offset.y, t.offset.x)) - angle);
      cannonPaint();
      mounted(ti);
      ctx.beginPath();
      ctx.arc(0, 0, t.radius * radius, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
      ctx.restore();
    });

    ctx.restore();
  }

  public static hasDrones(def: Protocol.TankDef | undefined): boolean {
    return def?.tags.includes('drones') ?? false;
  }

  public static reach(def: Protocol.TankDef): number {
    let reach = 1;
    const extend = (origin: {x: number; y: number}, poly: Protocol.IPoly) => {
      const polyScale = poly.radius / def.bbox.radius;
      for (const v of poly.vertices) {
        reach = Math.max(reach, Math.hypot(origin.x + v.x * polyScale, origin.y + v.y * polyScale));
      }
    };
    for (const c of def.cannons) {
      const mount = c.turret === null ? null : def.turrets[c.turret]?.offset;
      const dist = mount ? {x: c.dist.x + Math.hypot(mount.x, mount.y), y: c.dist.y} : c.dist;
      extend(dist, c.bbox);
      for (const p of c.parts) extend({x: dist.x + p.offset.x, y: dist.y + p.offset.y}, p.bbox);
    }
    return reach;
  }

  private static cannon(
    ctx: CanvasRenderingContext2D,
    c: Protocol.CannonDef,
    radius: number,
    scale: number,
    recoil: number
  ) {
    ctx.save();
    ctx.rotate(c.angleOffset);
    ctx.translate(c.dist.x * radius, c.dist.y * radius);
    ctx.translate(-recoil * radius * c.retract, 0);

    Tank.polygon(ctx, c.bbox.vertices, c.bbox.radius * scale);
    for (const part of c.parts) {
      ctx.save();
      ctx.translate(part.offset.x * radius, part.offset.y * radius);
      Tank.polygon(ctx, part.bbox.vertices, part.bbox.radius * scale);
      ctx.restore();
    }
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

  public render(canvas: Canvas, def: Protocol.TankDef, dt: number) {
    const ctx = canvas.getCtx();
    ctx.lineWidth = canvas.camera.lineWidth();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    this.healthBar.update(dt, this.health, this.maxHealth);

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
      (c) => canvas.tone(c),
      this.turrets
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

    const smallest = canvas.hud.touch ? TOUCH_NAME_SIZE * canvas.hud.scale : 0;
    const nameSize = Math.max(screenRadius * NAME_SIZE, smallest);
    canvas.drawText(ctx, this.name, screen.x, screen.y - screenRadius - nameSize, nameSize, nameSize * NAME_OUTLINE, {
      fontWeight: 'normal',
      fontFamily: 'Fredoka, Arial',
    });
  }
}
