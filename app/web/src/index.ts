import type {Protocol} from '@/controller/Protocol';

import {Controller} from '@/controller';
import {World} from './world';
import {Player} from './player';
import {UI} from './ui';

export const SYNC_BASE_FOV = 0.55;
export const SYNC_READY_FOV = 0.37;

export class Game {
  private state: Game.State = Game.State.Ready;

  private controller: Controller;
  private world: World;
  private player: Player;
  private ui: UI;

  constructor(app: HTMLElement) {
    const canvas = document.createElement('canvas');
    app.appendChild(canvas);

    this.controller = new Controller(this, 'ws://localhost:3001/');
    this.world = new World(canvas, {tanks: []}); //TODO: render defs cache
    this.player = new Player();
    this.player.inputs.setup(this.world.render.canvas, (e) => {
      if (
        e.code === 'Enter' &&
        this.state === Game.State.Playing &&
        this.player.isDead() &&
        this.controller.isConnected()
      ) {
        this.player.clearDeath();
        this.controller.joinGame(this.ui.getName());
      }

      // stats
      if (e.key >= '1' && e.key <= '8') {
        const stat = parseInt(e.key) - 1;
        this.controller.upgradeStat(stat);
      }
    });

    this.ui = new UI(this.controller, this.player.inputs, this.controller.joinGame.bind(this.controller));
  }

  private lastTick = 0;
  public async start(): Promise<void> {
    try {
      await this.controller.connect();
    } catch (e) {
      console.warn('could not connect to server');
    }
    this.lastTick = performance.now();
    try {
      this.gameLoop();
    } catch (e) {
      console.error(e);
    }

    window.addEventListener('beforeunload', () => this.controller.disconnect());
  }

  // onPacket
  public p_pong(payload: Protocol.Packet.Input.Pong) {
    this.player.setId(payload.playerId);
  }

  public p_welcome(payload: Protocol.Packet.Input.Welcome) {
    this.world.clear();
    this.player.reset();
    this.player.setId(payload.playerId);
    this.world.setBounds(payload.worldBounds);
    this.world.setDefs(payload.defs);
  }

  public p_delta(payload: Protocol.Packet.Input.Delta) {
    this.world.update.applyDelta(payload, this.controller.tps);
  }

  public p_playerJoined(payload: Protocol.Packet.Input.PlayerJoined) {
    console.log('Player ' + payload.id + ' joined');
    if (payload.id === this.player.getId()) {
      this.world.clear();
      this.player.clearDeath();
      this.state = Game.State.Playing;
    }
  }

  public p_playerLeft(payload: Protocol.Packet.Input.PlayerLeft) {
    console.log('Player ' + payload.id + ' left');
  }

  public p_death(payload: Protocol.Packet.Input.Death) {
    this.player.setDeath(payload);
  }

  //

  private gameLoop = (): void => {
    requestAnimationFrame(this.gameLoop);

    const now = performance.now();
    const dt = (now - this.lastTick) / 1000;
    this.lastTick = now;

    this.ui.updateStatus(this.controller.isConnected());
    if (!this.controller.isConnected()) {
      if (this.state === Game.State.Playing) {
        this.world.clear();
        this.player.reset();
        console.error('connection lost');
        this.state = Game.State.Ready;
        this.ui.setVisible(true);
      }
      return;
    }

    if (this.state === Game.State.Playing) {
      this.ui.setVisible(false);

      this.world.update.locals(dt);

      this.player.retrieve(this.world.getTank.bind(this.world));
      const localTank = this.player.getTank();
      if (localTank) {
        const input = this.player.buildInput(this.world.render.canvas);
        if (input) this.controller.input(input);
        this.world.spectate(dt, localTank.pos, localTank.fov);
      } else {
        const death = this.player.getDeath();
        if (death) this.world.spectateDeath(death, dt);
        else console.error('No player & no death');
      }

      this.world.render.render(
        this.player,
        this.controller.latency,
        this.controller.avgPacketSize,
        this.controller.tps,
        this.world.bounds,
        dt
      );

      if (localTank) this.ui.renderEvolution(this.world.render.canvas, localTank, this.world.render.defs.get(), dt);
    } else if (this.state === Game.State.Ready) {
      this.ui.setVisible(true);

      this.world.spectate(dt, {x: 0, y: 0}, SYNC_READY_FOV, 0);
      this.world.render.render(this.player, 0, 0, 0, this.world.bounds, dt);
    }
  };
}
export namespace Game {
  export enum State {
    NotReady,
    Ready,
    Playing,
  }
}
