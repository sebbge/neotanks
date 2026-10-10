import type {Vec2} from '@/types';
import {Rect} from '@/types';
import type {Protocol} from '@/controller/Protocol';

import {Entities, Tank, type Entity} from './entity';
import {Updater} from './update';
import {Renderer} from './render';
export class World {
  private entities: Entities;
  public update: Updater;
  public render: Renderer;
  public bounds: Rect | null = null;

  constructor(canvas: HTMLCanvasElement, defs: Protocol.Defs) {
    this.entities = new Entities();
    this.update = new Updater(this.entities);
    this.render = new Renderer(this.entities, canvas, defs);
  }

  public clear() {
    this.update.clear();
    this.render.clear();
    this.render.grid();
  }

  public setDefs(defs: Protocol.Defs) {
    this.render.updateDefs(defs);
  }

  public setBounds(bounds: Rect) {
    this.bounds = bounds;
  }

  public setTickRate(rate: number) {
    this.update.clock.rate = rate;
  }

  public setXpTable(table: number[]) {
    this.render.setXpTable(table);
  }

  public selfTank(): Tank | undefined {
    return this.update.selfTank();
  }

  public entity(slot: number | null): Entity | undefined {
    return slot === null ? undefined : this.entities.get(slot);
  }

  public isAlive(entity: Entity): boolean {
    return this.entities.get(entity.slot) === entity;
  }

  public spectate(dt: number, pos: Vec2, fov?: number, smooth?: number) {
    this.render.canvas.camera.follow(dt, pos, fov, smooth);
  }

  public spectateTarget(target: Entity | null, dt: number) {
    if (target && this.isAlive(target)) this.spectate(dt, target.pos);
  }
}

export type {Canvas} from './render';
