import type {Canvas, Camera} from '@/game/world';
import {Vec2} from '@/types';

export class Inputs {
  public keys: Set<string> = new Set();
  public mousePos: Vec2 = Vec2.zero();
  public leftClick = false;
  public rightClick = false;

  constructor() {}

  public setup(canvas: Canvas, camera: Camera, onKey: (e: KeyboardEvent) => void): void {
    canvas.getElement().addEventListener('mousemove', (e) => {
      this.mousePos = camera.screenToCanvas(e.clientX, e.clientY);
    });
    canvas.getElement().addEventListener('mousedown', (e) => {
      if (e.button === 0) this.leftClick = true;
      if (e.button === 1) this.rightClick = true;
    });
    canvas.getElement().addEventListener('mouseup', (e) => {
      if (e.button === 0) this.leftClick = false;
      if (e.button === 1) this.rightClick = false;
    });

    // keyboard
    window.addEventListener('keydown', (e) => {
      this.keys.add(e.code);
      onKey(e);
    });

    window.addEventListener('keyup', (e) => this.keys.delete(e.code));
  }
}
