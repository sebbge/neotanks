import type {Canvas} from '@/world/render';
import type {Device, Reading} from '.';

import {Vec2} from '@/types';

export class Desktop implements Device {
  private keys: Set<string> = new Set();
  private mouse: Vec2 = Vec2.zero();
  private leftClick = false;
  private rightClick = false;

  public setup(canvas: Canvas, onKey: (e: KeyboardEvent) => void): void {
    canvas.getElement().addEventListener('mousemove', (e) => {
      if (e.movementX || e.movementY) canvas.screen.touch = false;
      this.mouse = canvas.screen.at(e.clientX, e.clientY);
      canvas.hud.cursor = canvas.hud.from(this.mouse);
    });
    canvas.getElement().addEventListener('mousedown', (e) => {
      if (e.button === 0) this.leftClick = !canvas.hud.press(canvas.hud.at(e.clientX, e.clientY));
      if (e.button === 2) this.rightClick = true;
    });
    canvas.getElement().addEventListener('mouseup', (e) => {
      if (e.button === 0) this.leftClick = false;
      if (e.button === 2) this.rightClick = false;
    });
    canvas.getElement().addEventListener('contextmenu', (e) => e.preventDefault());

    // keyboard
    window.addEventListener('keydown', (e) => {
      this.keys.add(e.code);
      onKey(e);
    });

    window.addEventListener('keyup', (e) => this.keys.delete(e.code));
  }

  public read(canvas: Canvas, from: Vec2): Reading {
    const move = Vec2.zero();
    if (this.keys.has('KeyW') || this.keys.has('ArrowUp')) move.y -= 1;
    if (this.keys.has('KeyS') || this.keys.has('ArrowDown')) move.y += 1;
    if (this.keys.has('KeyA') || this.keys.has('ArrowLeft')) move.x -= 1;
    if (this.keys.has('KeyD') || this.keys.has('ArrowRight')) move.x += 1;

    const target = canvas.camera.screenToWorld(this.mouse.x, this.mouse.y);
    const aim = new Vec2(target.x - from.x, target.y - from.y);
    return {move, aim, fire: this.leftClick, alt: this.rightClick};
  }
}
