import type {Vec2} from '@/types';
import {Rect} from '@/types';
import type {Protocol} from '@/controller/Protocol';

import {Entities, Tank} from './entity';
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
    this.entities.clear();
    this.render.clear();
    this.render.grid();
  }

  public setDefs(defs: Protocol.Defs) {
    this.render.updateDefs(defs);
  }

  public setBounds(bounds: Rect) {
    this.bounds = bounds;
  }

  public getTank = (id: number): Tank | undefined => {
    return this.entities.tanks.get(id);
  };

  public spectate(dt: number, pos: Vec2, fov?: number, smooth?: number) {
    this.render.canvas.camera.follow(dt, pos, fov, smooth);
  }

  public spectateDeath(death: Protocol.Packet.Input.Death, dt: number) {
    console.log(death);
    const killerTank = this.entities.tanks.get(death.killerId);
    if (killerTank) this.spectate(dt, killerTank.pos, killerTank.fov);
    else {
      const killerShape = this.entities.shapes.get(death.killerId);
      if (killerShape) this.spectate(dt, killerShape.pos);
      else this.spectate(dt, {x: 0, y: 0});
    }
  }
}

export type {Canvas} from './render';
