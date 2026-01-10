import {Vec2} from '@/types';

import type {Death} from '@/controller/protocol/input';

import {Controller} from '@/controller';

type GameState = 'join' | 'playing';

import {World} from './world';
import {Inputs} from './inputs';
export class Game {
  private controller: Controller;
  public world: World;
  private inputs: Inputs;

  private lastTime = 0;
  private running = false;

  // ui state
  public playerId: number = 0;
  public state: GameState = 'join';
  private playerName = '';
  private latency = '';
  public death: Death | null = null;

  constructor(app: HTMLElement) {
    const canvas = document.createElement('canvas');
    canvas.id = 'game';
    app.appendChild(canvas);

    this.world = new World(canvas, {
      tanks: [], //TODO: render defs cache
    });

    this.controller = new Controller(this, 'ws://localhost:3001/');

    this.inputs = new Inputs();
    this.inputs.setup(this.world.render.canvas, this.world.render.camera, (e) => {
      // enter: join
      if (e.code === 'Enter' && this.state === 'join' && this.controller.isConnected()) {
        //TODO: name selection
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.controller.joinGame(this.playerName);
      }

      // enter: respawn
      if (e.code === 'Enter' && this.death && this.controller.isConnected()) {
        this.death = null;
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.controller.joinGame(this.playerName);
      }

      // stats
      if (e.key >= '1' && e.key <= '8') {
        const stat = parseInt(e.key) - 1;
        this.controller.upgradeStat(stat);
      }
    });
  }

  public async start(): Promise<void> {
    try {
      await this.controller.connect();
    } catch (e) {
      console.warn('could not connect to server');
    }

    this.running = true;
    this.lastTime = performance.now();
    this.gameLoop();
  }

  public stop(): void {
    this.running = false;
    this.controller.disconnect();
  }

  private gameLoop = (): void => {
    if (!this.running) return;

    const now = performance.now();
    const dt = (now - this.lastTime) / 1000;
    this.lastTime = now;

    const input = this.world.update.updateLocals(
      this.world.entities,
      this.world.render.camera,
      this.inputs,
      this.death,
      this.playerId,
      dt
    );
    if (input) this.controller.sendInput(input);

    this.world.render.canvas
      .getCtx()
      .clearRect(0, 0, this.world.render.canvas.getDimensions().width, this.world.render.canvas.getDimensions().height);
    if (this.state === 'join') this.renderJoinScreen();
    else this.world.render.render(this.world.entities, this.playerId, this.latency, this.death, dt);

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
