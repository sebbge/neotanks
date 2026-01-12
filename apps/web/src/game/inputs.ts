import {Vec2} from '@/types';

import type {Canvas} from '@/game/world';
export class Inputs {
  public keys: Set<string> = new Set();
  public mousePos: Vec2 = Vec2.zero();
  public leftClick = false;
  public rightClick = false;

  public setup(canvas: Canvas, onKey: (e: KeyboardEvent) => void): void {
    canvas.getElement().addEventListener('mousemove', (e) => {
      this.mousePos = canvas.camera.screenToCanvas(e.clientX, e.clientY);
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
