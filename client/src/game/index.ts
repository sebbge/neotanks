import type {Vec2} from '@/types';

import {Connection, MessageType} from '@/connection';
import type {TankState, BulletState, ShapeState, DeathInfo} from '@/game/models';

import {World} from './World';
import {Camera} from './Camera';
import {Engine} from './Engine';

type GameState = 'join' | 'playing';

export class Game {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;

  private connection: Connection;
  private world: World;
  private camera: Camera;

  private lastTime = 0;
  private running = false;

  // inputs state
  private keys: Set<string> = new Set();
  private mousePos: Vec2 = {x: 0, y: 0};
  private mouseDown = false;

  // ui state
  private state: GameState = 'join';
  private showJoinScreen = true;
  private playerName = '';
  private latency = 0;
  private deathInfo: DeathInfo | null = null;

  constructor(app: HTMLElement) {
    const canvas = document.createElement('canvas');
    canvas.id = 'game';
    app.appendChild(canvas);

    this.canvas = canvas;
    this.ctx = canvas.getContext('2d')!;

    this.camera = new Camera(this.canvas);
    const engine = new Engine(this.canvas, this.camera);
    this.world = new World(engine);

    this.connection = new Connection('ws:/localhost:3001', this.onPacket.bind(this));

    this.setupInputs();
  }

  private onPacket(type: number, payload: unknown): void {
    switch (type) {
      case MessageType.WorldState: {
        const data = payload as {tanks: TankState[]; bullets: BulletState[]; shapes: ShapeState[]};
        this.world.update(data);
        break;
      }

      case MessageType.Welcome: {
        const {playerId, worldBounds} = payload as {playerId: number; worldBounds: {min: Vec2; max: Vec2}};

        this.world.localPlayerId = playerId;
        this.world.bounds = worldBounds;
        this.state = 'playing';
        this.deathInfo = null;
        break;
      }

      case MessageType.PlayerLeft: {
        const {id} = payload as {id: number};
        this.world.tanks.delete(id);
        break;
      }

      case MessageType.Pong: {
        this.latency = (payload as {latency: number}).latency;
        break;
      }

      case MessageType.Death: {
        const {victimId, victimName, killerName, level, score, kills} = payload as {
          victimId: number;
          victimName: string;
          killerName: string;
          level: number;
          score: number;
          kills: number;
        };

        if (victimId === this.world.localPlayerId) {
          this.deathInfo = {killerName, level, score, kills};
          this.world.localPlayerId = null;
        }
        break;
      }
    }
  }

  private setupInputs(): void {
    this.canvas.addEventListener('mousemove', (e) => {
      this.mousePos = this.camera.screenToCanvas(e.clientX, e.clientY);
    });

    // shoot
    this.canvas.addEventListener('mousedown', (e) => {
      if (e.button === 0) this.mouseDown = true;
    });
    this.canvas.addEventListener('mouseup', (e) => {
      if (e.button === 0) this.mouseDown = false;
    });

    // keyboard
    window.addEventListener('keydown', (e) => {
      this.keys.add(e.code);

      // enter: join
      if (e.code === 'Enter' && this.state === 'join' && this.connection.connected) {
        //TODO: name selection
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.connection.join(this.playerName);
      }

      // enter: respawn
      if (e.code === 'Enter' && this.deathInfo && this.connection.connected) {
        this.deathInfo = null;
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.connection.join(this.playerName);
      }

      // stats
      if (e.key >= '1' && e.key <= '8') {
        const statIndex = parseInt(e.key) - 1;
        this.connection.upgradeStat(statIndex);
      }
    });

    window.addEventListener('keyup', (e) => {
      this.keys.delete(e.code);
    });

    // touch
    this.canvas.addEventListener('touchmove', (e) => {
      e.preventDefault();
      const touch = e.touches[0];
      if (touch) this.mousePos = this.camera.screenToCanvas(touch.clientX, touch.clientY);
      if (this.state === 'join' && this.connection.connected) {
        //TODO: name selection
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.connection.join(this.playerName);
      }
    });

    this.canvas.addEventListener('touchstart', () => (this.mouseDown = true));
    this.canvas.addEventListener('touchend', () => (this.mouseDown = false));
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

    const input = this.world.updateLocals(dt, this.keys, this.mousePos, this.mouseDown);
    if (input) this.connection.sendInput(input);

    this.ctx.clearRect(0, 0, this.canvas.width, this.canvas.height);
    if (this.state === 'join') this.renderJoinScreen();
    else this.world.render(dt, this.canvas, this.ctx, this.latency, this.deathInfo);

    requestAnimationFrame(this.gameLoop);
  };

  public renderJoinScreen(): void {
    const ctx = this.ctx;
    const centerX = this.canvas.width / 2;
    const centerY = this.canvas.height / 2;

    this.ctx.fillStyle = '#333';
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
