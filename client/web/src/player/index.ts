import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';

import type {World} from '@/world';
import type {Tank} from '@/world/entity';
import {Inputs} from './inputs';

export class Player {
  private id: number | null = null;
  private tank: Tank | null | undefined;
  private death: Protocol.Packet.Input.Death | null = null;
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

  public setDeath(death: Protocol.Packet.Input.Death) {
    this.death = death;
    this.deadTank = this.tank ?? null;
    this.tank = null;
  }

  public clearDeath(): void {
    this.death = null;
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
    this.tank.kills = self.kills;
    this.tank.stats = self.stats;
    this.tank.fov = self.fov;
    this.tank.vitals = self.vitals;
    this.tank.radar = self.radar;
    this.tank.leader = self.leader;
    if (this.death) this.clearDeath();
  }

  public buildInput(canvas: Canvas, def: Protocol.TankDef | undefined): Protocol.Packet.Output.Input | null {
    if (!this.tank) return null;

    const {move, aim, fire, alt, auto} = this.inputs.read(canvas, this.tank.pos, def);
    const dx = Math.round(aim.x);
    const dy = Math.round(aim.y);

    if (dx !== 0 || dy !== 0) this.tank.tAngle = Math.atan2(dy, dx);

    return {move, dx, dy, leftClick: fire, rightClick: alt, auto};
  }
}

export type {Inputs};
