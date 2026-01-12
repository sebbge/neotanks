import type {Rect, Vec2} from '@/types';
import type {Defs} from '@/controller/protocol';

import {Entities, Tank} from './entity';
import {Updater} from './update';
import {Renderer} from './render';
import type {Death} from '@/controller/protocol/input';
export class World {
  private entities: Entities;
  public update: Updater;
  public render: Renderer;

  constructor(canvas: HTMLCanvasElement, defs: Defs) {
    this.entities = new Entities();
    this.update = new Updater(this.entities);
    this.render = new Renderer(this.entities, canvas, defs);
  }

  public setDefs(defs: Defs) {
    this.render.updateDefs(defs);
  }

  public setBounds(bounds: Rect) {
    this.render.updateBounds(bounds);
  }

  public getTank = (id: number): Tank | undefined => {
    return this.entities.tanks.get(id);
  };

  public spectate(pos: Vec2, fov: number) {
    this.render.canvas.camera.follow(pos, fov);
  }

  public spectateDeath(death: Death) {
    const killerTank = this.entities.tanks.get(death.killerId);
    if (killerTank) this.spectate(killerTank.pos, killerTank.fov);
    else {
      const killerShape = this.entities.shapes.get(death.killerId);
      if (killerShape) this.spectate(killerShape.pos, 1);
      else this.spectate({x: 0, y: 0}, 1);
    }
  }
}

export type {Canvas, Camera} from './render';
