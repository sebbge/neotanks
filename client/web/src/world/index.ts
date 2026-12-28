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
  public bases: Protocol.Packet.Input.Base[] = [];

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

  public setBases(bases: Protocol.Packet.Input.Base[]) {
    this.bases = bases;
    this.render.bases = bases;
  }

  public setBaseTeams(teams: (number | null)[]) {
    teams.forEach((team, i) => {
      const base = this.bases[i];
      if (base) base.team = team;
    });
  }

  public setTickRate(rate: number) {
    this.update.clock.rate = rate;
    this.render.tickRate = rate;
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

  public spectate(dt: number, pos: Vec2, fov?: number, smooth?: number) {
    this.render.canvas.camera.follow(dt, pos, fov, smooth);
  }

  public spectateFocus(dt: number, fov: number) {
    const focus = this.update.self.focus;
    const target = focus && 'slot' in focus ? this.entity(focus.slot) : undefined;
    const base = focus && 'base' in focus ? this.bases[focus.base] : undefined;
    if (target) this.spectate(dt, target.pos, fov);
    else if (base) this.spectate(dt, base.area.center(), fov);
    else if (this.bounds) this.spectate(dt, this.bounds.center(), fov);
  }
}

export type {Canvas} from './render';
