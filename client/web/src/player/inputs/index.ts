import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';

import type {Vec2} from '@/types';
import {Tank} from '@/world/entity';
import {Desktop} from './Desktop';
import {Sticks} from './Sticks';

export interface Reading {
  move: Vec2;
  aim: Vec2;
  fire: boolean;
  alt: boolean;
}

export interface Device {
  read(canvas: Canvas, from: Vec2): Reading;
}

export class Inputs {
  public auto = false;
  public readonly sticks = new Sticks();
  private readonly desktop = new Desktop();

  public setup(canvas: Canvas, onKey: (e: KeyboardEvent) => void): void {
    this.desktop.setup(canvas, onKey);
    this.sticks.setup(canvas);
  }

  public read(canvas: Canvas, from: Vec2, def: Protocol.TankDef | undefined): Reading & {auto: boolean} {
    const {touch} = canvas.hud;
    const device: Device = touch ? this.sticks : this.desktop;
    const reading = device.read(canvas, from);
    const released = touch && !reading.fire && Tank.hasDrones(def);
    return {...reading, auto: this.auto || released};
  }
}
