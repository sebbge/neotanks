import {LocalPlayer} from '@/game/world/entity';

import {Controller} from '@/controller';
import {World} from './world';
import {Inputs} from './inputs';
export enum GameState {
  Idle,
  Playing,
}
export class Game {
  private controller: Controller;
  public world: World;
  private inputs: Inputs;
  public state: GameState = GameState.Idle;

  public player: LocalPlayer;

  private lastTick = 0;

  constructor(app: HTMLElement) {
    const canvas = document.createElement('canvas');
    canvas.id = 'game';
    app.appendChild(canvas);

    this.controller = new Controller(this, 'ws://localhost:3001/');
    this.world = new World(canvas, {tanks: []}); //TODO: render defs cache
    this.inputs = new Inputs();
    this.inputs.setup(this.world.render.canvas, (e) => {
      // enter: join
      if (e.code === 'Enter' && this.state === GameState.Idle && this.controller.isConnected()) {
        //TODO: name selection
        this.controller.joinGame('Tank' + Math.floor(Math.random() * 1000));
      }

      // enter: respawn
      if (e.code === 'Enter' && this.player.death && this.controller.isConnected()) {
        this.player.death = null;
        this.controller.joinGame('Tank' + Math.floor(Math.random() * 1000));
      }

      // stats
      if (e.key >= '1' && e.key <= '8') {
        const stat = parseInt(e.key) - 1;
        this.controller.upgradeStat(stat);
      }
    });
    this.player = new LocalPlayer(this.inputs);
  }

  public async start(): Promise<void> {
    try {
      await this.controller.connect();
      this.lastTick = performance.now();
      this.gameLoop();
    } catch (e) {
      console.warn('could not connect to server');
    }
  }

  public stop(): void {
    this.controller.disconnect();
  }

  private gameLoop = (): void => {
    if (!this.controller.isConnected()) return;

    const now = performance.now();
    const dt = (now - this.lastTick) / 1000;
    this.lastTick = now;

    if (this.state === GameState.Playing) {
      this.world.update.locals(dt);

      this.player.retrieve(this.world.getTank);
      if (this.player.tank) {
        const input = this.player.buildInput(this.world.render.canvas);
        if (input) this.controller.sendInput(input);
        this.world.spectate(this.player.tank.pos, this.player.tank.fov);
      } else if (this.player.death) this.world.spectateDeath(this.player.death);
      else console.error('Invalid state. No player & no death');

      this.world.render.clear();
      this.world.render.render(this.player, this.controller.latency, dt);
    } else if (this.state === GameState.Idle) {
      this.renderJoinScreen();
    }

    requestAnimationFrame(this.gameLoop);
  };

  public renderJoinScreen(): void {
    const ctx = this.world.render.canvas.getCtx();
    const canvasD = this.world.render.canvas.getDimensions();
    const centerX = canvasD.width / 2;
    const centerY = canvasD.height / 2;

    ctx.fillStyle = '#333';
    ctx.font = 'bold 64px Arial';
    ctx.textAlign = 'center';
    ctx.fillText('Tanks2D', centerX, centerY - 100);

    ctx.font = '24px Arial';
    ctx.fillStyle = '#555';
    ctx.fillText('Press ENTER to play', centerX, centerY);

    ctx.font = '16px Arial';
    ctx.fillText('WASD to move, Mouse to aim, Click to shoot', centerX, centerY + 40);
    ctx.fillText('Press 1-8 to upgrade stats', centerX, centerY + 65);

    ctx.fillStyle = this.controller.isConnected() ? '#2ecc71' : '#e74c3c';
    ctx.fillText(this.controller.isConnected() ? '● Connected' : '○ Connecting...', centerX, centerY + 120);
  }
}
