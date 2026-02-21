import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';

import {Vec2} from '@/types';
import {Tank} from '@/world/entity';

export class Player {
  private id: number | null = null;
  private tank: Tank | null | undefined;
  private death: Protocol.Packet.Input.Death | null = null;
  public inputs: Inputs = new Inputs();

  public getId(): number | null {
    return this.id;
  }

  public setId(playerId: number): void {
    this.id = playerId;
  }
  //
  public isDead(): boolean {
    return !!this.death && !this.tank;
  }

  public getDeath(): Protocol.Packet.Input.Death | null {
    return this.death;
  }

  public setDeath(death: Protocol.Packet.Input.Death) {
    if (death.victimId === this.id) {
      this.death = death;
      this.id = null;
      this.tank = null;
    }
  }

  public clearDeath(): void {
    this.death = null;
  }

  public reset(): void {
    this.id = null;
    this.tank = null;
    this.death = null;
  }
  //

  public getTank(): Tank | null {
    return this.tank ?? null;
  }

  public retrieve(getTank: (id: number) => Tank | undefined): void {
    if (!this.id) return;
    if (this.tank && this.tank.id === this.id) return;
    this.tank = getTank(this.id);
  }

  public buildInput(canvas: Canvas): Protocol.Packet.Output.Input | null {
    if (!this.tank) return null;

    let moveX = 0;
    let moveY = 0;
    if (this.inputs.keys.has('KeyW') || this.inputs.keys.has('ArrowUp')) moveY -= 1;
    if (this.inputs.keys.has('KeyS') || this.inputs.keys.has('ArrowDown')) moveY += 1;
    if (this.inputs.keys.has('KeyA') || this.inputs.keys.has('ArrowLeft')) moveX -= 1;
    if (this.inputs.keys.has('KeyD') || this.inputs.keys.has('ArrowRight')) moveX += 1;

    const mouseWorldPos = canvas.camera.screenToWorld(this.inputs.mousePos.x, this.inputs.mousePos.y);
    const targetAngle = Math.atan2(mouseWorldPos.y - this.tank.pos.y, mouseWorldPos.x - this.tank.pos.x);

    this.tank.tAngle = targetAngle;

    return {
      x: moveX,
      y: moveY,
      angle: targetAngle,
      leftClick: this.inputs.leftClick,
      rightClick: this.inputs.rightClick,
      mouseX: mouseWorldPos.x,
      mouseY: mouseWorldPos.y,
    };
  }
}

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
}
