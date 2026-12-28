import type {Canvas} from '@/world/render';
import type {Device, Reading} from '.';

import {Vec2} from '@/types';

export class Stick {
  public static readonly REACH = 50;
  private static readonly DEAD_ZONE = 0.15;

  private id: number | null = null;
  public origin = Vec2.zero();
  public tilt = Vec2.zero();

  public get held(): boolean {
    return this.id !== null;
  }

  public get tilted(): boolean {
    return this.tilt.x !== 0 || this.tilt.y !== 0;
  }

  public follows(id: number): boolean {
    return this.id === id;
  }

  public start(id: number, at: Vec2): void {
    this.id = id;
    this.origin = at;
  }

  public drag(at: Vec2): void {
    const dx = at.x - this.origin.x;
    const dy = at.y - this.origin.y;
    const dist = Math.hypot(dx, dy);
    const reach = Math.max(Stick.REACH, dist);
    this.tilt = dist < Stick.REACH * Stick.DEAD_ZONE ? Vec2.zero() : new Vec2(dx / reach, dy / reach);
  }

  public end(): void {
    this.id = null;
    this.tilt = Vec2.zero();
  }
}

export class Sticks implements Device {
  public readonly left = new Stick();
  public readonly right = new Stick();
  public repel = false;
  private facing = new Vec2(1, 0);

  public setup(canvas: Canvas): void {
    const on = (type: 'touchstart' | 'touchmove' | 'touchend' | 'touchcancel', run: (id: number, at: Vec2) => void) =>
      canvas.getElement().addEventListener(
        type,
        (e) => {
          e.preventDefault();
          for (const t of Array.from(e.changedTouches)) run(t.identifier, canvas.hud.at(t.clientX, t.clientY));
        },
        {passive: false}
      );

    on('touchstart', (id, at) => {
      canvas.screen.touch = true;
      canvas.hud.cursor = null;
      if (canvas.hud.press(at)) return;
      const stick = at.x < canvas.hud.width / 2 ? this.left : this.right;
      if (!stick.held) stick.start(id, at);
    });
    on('touchmove', (id, at) => this.of(id)?.drag(at));
    on('touchend', (id) => this.of(id)?.end());
    on('touchcancel', (id) => this.of(id)?.end());
  }

  private of(id: number): Stick | undefined {
    return [this.left, this.right].find((stick) => stick.follows(id));
  }

  public read(canvas: Canvas): Reading {
    const {left, right} = this;
    const guide = right.held ? right : left;
    if (guide.tilted) this.facing = guide.tilt;

    const reach = canvas.screen.height / 2 / canvas.camera.getScale();
    return {
      move: left.tilt,
      aim: new Vec2(this.facing.x * reach, this.facing.y * reach),
      fire: right.held,
      alt: this.repel,
    };
  }
}
