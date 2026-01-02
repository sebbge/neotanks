import {Vec2} from '@/types';

import {MessageType} from '@/protocol';
import type {Death} from '@/protocol/input';

import {Connection} from './Connection';
import {World} from './world';

import type {Payload} from '@/protocol/input/types';
import type {Init, Delta} from '@/protocol/input/types';

type GameState = 'join' | 'playing';

export class Game {
  private connection: Connection;
  private world: World;

  private lastTime = 0;
  private running = false;

  // inputs state
  private iKeys: Set<string> = new Set();
  private iMousePos: Vec2 = Vec2.zero();
  private iMouseDown = false;

  // ui state
  private state: GameState = 'join';
  private playerName = '';
  private latency = '';
  private death: Death | null = null;

  constructor(app: HTMLElement) {
    const canvas = document.createElement('canvas');
    canvas.id = 'game';
    app.appendChild(canvas);

    this.world = new World(canvas, {
      tanks: [], //TODO: render defs cache
    });

    this.connection = new Connection('ws://localhost:3001/', this.onPacket.bind(this));

    this.setupInputs();
  }

  private onPacket(type: number, payload: Payload): void {
    switch (type) {
      case MessageType.Init: {
        const {playerId, worldBounds, defs, world} = payload as Init;

        this.world.localPlayerId = playerId;
        this.world.bounds = worldBounds;
        this.world.setDefs(defs);
        this.world.applySnapshot(world);
        this.state = 'playing';
        this.death = null;
        break;
      }

      case MessageType.Delta: {
        if (this.state !== 'playing') break;
        this.world.applyDelta(payload as Delta);
        break;
      }

      case MessageType.PlayerLeft: {
        const {id} = payload as {id: number};
        this.world.tanks.delete(id);
        break;
      }

      case MessageType.Pong: {
        this.latency = this.connection.latency.toFixed(0);
        break;
      }

      case MessageType.Death: {
        const death = payload as Death;

        if (death.victimId === this.world.localPlayerId) {
          this.death = death;
          this.world.localPlayerId = null;
        }
        break;
      }
    }
  }

  private setupInputs(): void {
    this.world.engine.canvas.getElement().addEventListener('mousemove', (e) => {
      this.iMousePos = this.world.engine.canvas.camera.screenToCanvas(e.clientX, e.clientY);
    });

    // shoot
    this.world.engine.canvas.getElement().addEventListener('mousedown', (e) => {
      if (e.button === 0) this.iMouseDown = true;
    });
    this.world.engine.canvas.getElement().addEventListener('mouseup', (e) => {
      if (e.button === 0) this.iMouseDown = false;
    });

    // keyboard
    window.addEventListener('keydown', (e) => {
      this.iKeys.add(e.code);

      // enter: join
      if (e.code === 'Enter' && this.state === 'join' && this.connection.connected) {
        //TODO: name selection
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.connection.send(this.connection.protocol.client.join({name: this.playerName}));
      }

      // enter: respawn
      if (e.code === 'Enter' && this.death && this.connection.connected) {
        this.death = null;
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.connection.send(this.connection.protocol.client.join({name: this.playerName}));
      }

      // stats
      if (e.key >= '1' && e.key <= '8') {
        const stat = parseInt(e.key) - 1;
        this.connection.send(this.connection.protocol.client.upgrade({stat}));
      }
    });

    window.addEventListener('keyup', (e) => {
      this.iKeys.delete(e.code);
    });

    // touch
    this.world.engine.canvas.getElement().addEventListener('touchmove', (e) => {
      e.preventDefault();
      const touch = e.touches[0];
      if (touch) this.iMousePos = this.world.engine.canvas.camera.screenToCanvas(touch.clientX, touch.clientY);
      if (this.state === 'join' && this.connection.connected) {
        //TODO: name selection
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.connection.send(this.connection.protocol.client.join({name: this.playerName}));
      }
    });

    this.world.engine.canvas.getElement().addEventListener('touchstart', () => (this.iMouseDown = true));
    this.world.engine.canvas.getElement().addEventListener('touchend', () => (this.iMouseDown = false));
  }

  public async start(): Promise<void> {
    try {
      await this.connection.connect();
    } catch (e) {
      console.warn('could not connect to server');
    }

    this.running = true;
    this.lastTime = performance.now();
    this.gameLoop();
  }

  public stop(): void {
    this.running = false;
    this.connection.disconnect();
  }

  private gameLoop = (): void => {
    if (!this.running) return;

    const now = performance.now();
    const dt = (now - this.lastTime) / 1000;
    this.lastTime = now;

    const input = this.world.updateLocals(dt, this.iKeys, this.iMousePos, this.iMouseDown, this.death);
    if (input) this.connection.input(input);

    this.world.engine.canvas
      .getCtx()
      .clearRect(0, 0, this.world.engine.canvas.getDimensions().width, this.world.engine.canvas.getDimensions().height);
    if (this.state === 'join') this.renderJoinScreen();
    else
      this.world.render(
        dt,
        this.world.engine.canvas.getElement(),
        this.world.engine.canvas.getCtx(),
        this.latency,
        this.death
      );

    requestAnimationFrame(this.gameLoop);
  };

  public renderJoinScreen(): void {
    const ctx = this.world.engine.canvas.getCtx();
    const canvasD = this.world.engine.canvas.getDimensions();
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

    ctx.fillStyle = this.connection.connected ? '#2ecc71' : '#e74c3c';
    ctx.fillText(this.connection.connected ? '● Connected' : '○ Connecting...', centerX, centerY + 120);
  }
}
