import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';

import {Vec2} from '@/types';
import type {World} from '@/world';
import type {Entity, Tank} from '@/world/entity';

export class Player {
  private id: number | null = null;
  private tank: Tank | null | undefined;
  private death: Protocol.Packet.Input.Death | null = null;
  private deathTarget: Entity | null = null;
  private deadTank: Tank | null = null;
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

  public getDeathTarget(): Entity | null {
    return this.deathTarget;
  }

  public setDeath(death: Protocol.Packet.Input.Death, killer: Entity | null) {
    this.death = death;
    this.deathTarget = killer;
    this.deadTank = this.tank ?? null;
    this.tank = null;
  }

  public clearDeath(): void {
    this.death = null;
    this.deathTarget = null;
    this.deadTank = null;
  }

  public reset(): void {
    this.tank = null;
    this.clearDeath();
  }
  //

  public getTank(): Tank | null {
    return this.tank ?? null;
  }

  public retrieve(world: World): void {
    const tank = world.selfTank() ?? null;
    this.tank = tank && tank !== this.deadTank ? tank : null;
    if (!this.tank) return;

    const self = world.update.self;
    this.tank.level = self.level;
    this.tank.xp = self.xp;
    this.tank.statPoints = self.statPoints;
    this.tank.stats = self.stats;
    this.tank.fov = self.fov;
    if (this.death) this.clearDeath();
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
    const dx = Math.round(mouseWorldPos.x - this.tank.pos.x);
    const dy = Math.round(mouseWorldPos.y - this.tank.pos.y);

    if (dx !== 0 || dy !== 0) this.tank.tAngle = Math.atan2(dy, dx);

    return {
      x: moveX,
      y: moveY,
      dx,
      dy,
      leftClick: this.inputs.leftClick,
      rightClick: this.inputs.rightClick,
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
