import type {Rect} from '@/types';
import type {Defs} from '@/controller/protocol';

import {Entities} from './entity';
import {Updater} from './update';
import {Renderer} from './render';
export class World {
  public entities: Entities;
  public update: Updater;
  public render: Renderer;

  constructor(canvas: HTMLCanvasElement, defs: Defs) {
    this.entities = new Entities();
    this.update = new Updater();
    this.render = new Renderer(canvas, defs);
  }

  public setDefs(defs: Defs) {
    this.render.updateDefs(defs);
  }

  public setBounds(bounds: Rect) {
    this.render.updateBounds(bounds);
  }
}

export type {Canvas, Camera} from './render';
