import {Connection} from '../network/Connection';
import {Camera} from './Camera';
import {ZoomCompensator} from './ZoomCompensator';
import {MessageType, ShapeType, STAT_NAMES} from '../types';
import type {TankState, BulletState, ShapeState} from '../types';

const DEFAULT_WORLD_SIZE = 4000;
const GRID_SIZE = 50;

interface Tank {
  id: number;
  x: number;
  y: number;
  targetX: number;
  targetY: number;
  angle: number;
  targetAngle: number;
  radius: number;
  health: number;
  maxHealth: number;
  level: number;
  xp: number;
  statPoints: number;
  color: string;
  barrelRecoil: number; // 0-1 visual barrel recoil effect
}

interface DeathEffect {
  x: number;
  y: number;
  radius: number;
  color: string;
  type: 'tank' | 'bullet' | 'shape';
  shapeType?: number;
  angle: number;
  alpha: number;
  scale: number;
  lifetime: number;
  maxLifetime: number;
}

export class Game {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private connection: Connection;
  private camera: Camera;
  private zoomCompensator!: ZoomCompensator;

  private tanks: Map<number, Tank> = new Map();
  private bullets: Map<number, BulletState> = new Map();
  private shapes: Map<number, ShapeState> = new Map();
  private shapeHitTimers: Map<number, number> = new Map();
  private deathEffects: DeathEffect[] = [];
  private localPlayerId: number | null = null;

  // input state
  private keys: Set<string> = new Set();
  private mouseX = 0;
  private mouseY = 0;
  private mouseDown = false;

  private lastTime = 0;
  private running = false;

  // UI state
  private showJoinScreen = true;
  private playerName = '';
  private latency = 0;
  private worldSize = DEFAULT_WORLD_SIZE;
  private deathInfo: {killerName: string; level: number; score: number; kills: number} | null = null;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d')!;
    this.camera = new Camera(canvas.width, canvas.height);

    this.connection = new Connection('ws://localhost:3001/ws', this.handleMessage.bind(this));

    this.setupCanvas();
    this.setupInput();
  }

  private setupCanvas(): void {
    this.zoomCompensator = new ZoomCompensator(this.canvas, (width, height) => {
      this.camera.resize(width, height);
    });
  }

  private setupInput(): void {
    this.canvas.addEventListener('mousemove', (e) => {
      const pos = this.zoomCompensator.screenToCanvas(e.clientX, e.clientY);
      this.mouseX = pos.x;
      this.mouseY = pos.y;
    });

    // shoot
    this.canvas.addEventListener('mousedown', (e) => {
      if (e.button === 0) this.mouseDown = true;
    });
    this.canvas.addEventListener('mouseup', (e) => {
      if (e.button === 0) this.mouseDown = false;
    });

    // keys
    window.addEventListener('keydown', (e) => {
      this.keys.add(e.code);

      // join
      if (e.code === 'Enter' && this.showJoinScreen && this.connection.connected) {
        this.playerName = 'Tank' + Math.floor(Math.random() * 1000);
        this.connection.join(this.playerName);
      }

      // respawn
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
      const pos = this.zoomCompensator.screenToCanvas(touch.clientX, touch.clientY);
      this.mouseX = pos.x;
      this.mouseY = pos.y;
    });

    this.canvas.addEventListener('touchstart', () => {
      this.mouseDown = true;
    });
    this.canvas.addEventListener('touchend', () => {
      this.mouseDown = false;
    });
  }

  private handleMessage(type: number, payload: unknown): void {
    switch (type) {
      case MessageType.Welcome: {
        const {playerId, worldSize} = payload as {playerId: number; worldSize: number};
        this.localPlayerId = playerId;
        this.worldSize = worldSize;
        this.showJoinScreen = false;
        this.deathInfo = null;
        break;
      }

      case MessageType.WorldState: {
        const data = payload as {tanks: TankState[]; bullets: BulletState[]; shapes: ShapeState[]};
        this.updateWorldState(data);
        break;
      }

      case MessageType.PlayerLeft: {
        const {id} = payload as {id: number};
        this.tanks.delete(id);
        break;
      }

      case MessageType.Pong: {
        this.latency = (payload as {latency: number}).latency;
        break;
      }

      case MessageType.Death: {
        const {killerName, level, score, kills} = payload as {
          killerName: string;
          level: number;
          score: number;
          kills: number;
        };
        this.deathInfo = {killerName, level, score, kills};
        this.localPlayerId = null;
        break;
      }
    }
  }

  private updateWorldState(data: {tanks: TankState[]; bullets: BulletState[]; shapes: ShapeState[]}): void {
    const receivedIds = new Set<number>();

    // tanks
    for (const state of data.tanks) {
      receivedIds.add(state.id);

      const existing = this.tanks.get(state.id);
      if (existing) {
        existing.targetX = state.x;
        existing.targetY = state.y;
        existing.targetAngle = state.angle;
        existing.radius = state.radius;
        existing.health = state.health;
        existing.maxHealth = state.maxHealth;
        existing.level = state.level;
        existing.xp = state.xp;
        existing.statPoints = state.statPoints;
        existing.color = state.color;
      } else {
        this.tanks.set(state.id, {
          id: state.id,
          x: state.x,
          y: state.y,
          targetX: state.x,
          targetY: state.y,
          angle: state.angle,
          targetAngle: state.angle,
          radius: state.radius,
          health: state.health,
          maxHealth: state.maxHealth,
          level: state.level,
          xp: state.xp,
          statPoints: state.statPoints,
          color: state.color,
          barrelRecoil: 0,
        });
      }
    }

    // deaths
    for (const id of this.tanks.keys()) {
      if (!receivedIds.has(id)) {
        const tank = this.tanks.get(id)!;
        if (id !== this.localPlayerId) {
          this.createDeathEffect(tank.x, tank.y, tank.radius, tank.color, 'tank', undefined, tank.angle);
        }
        this.tanks.delete(id);
      }
    }

    // bullets
    const newBulletIds = new Set(data.bullets.map((b) => b.id));
    const oldBulletIds = new Set(this.bullets.keys());
    for (const [id, bullet] of this.bullets) {
      if (!newBulletIds.has(id)) {
        this.createDeathEffect(bullet.x, bullet.y, bullet.radius, bullet.color, 'bullet', undefined, 0);
      }
    }

    // recoil for new bullets
    for (const bullet of data.bullets) {
      if (!oldBulletIds.has(bullet.id)) {
        const tank = this.tanks.get(bullet.ownerId);
        if (tank) tank.barrelRecoil = 1.0;
      }
    }

    this.bullets.clear();
    for (const bullet of data.bullets) {
      this.bullets.set(bullet.id, bullet);
    }

    // shapes
    const newShapeIds = new Set(data.shapes.map((s) => s.id));
    for (const [id, shape] of this.shapes) {
      if (!newShapeIds.has(id)) {
        this.createDeathEffect(shape.x, shape.y, shape.radius, shape.color, 'shape', shape.shapeType, shape.angle);
        this.shapeHitTimers.delete(id);
      }
    }

    // shape death
    for (const newShape of data.shapes) {
      const oldShape = this.shapes.get(newShape.id);
      if (oldShape && newShape.health < oldShape.health) {
        this.shapeHitTimers.set(newShape.id, 0.2); // 200ms flash
      }
    }

    this.shapes.clear();
    for (const shape of data.shapes) {
      this.shapes.set(shape.id, shape);
    }
  }

  async start(): Promise<void> {
    try {
      await this.connection.connect();
    } catch (e) {
      console.warn('could not connect to server');
    }

    this.running = true;
    this.lastTime = performance.now();
    this.gameLoop();
  }

  private gameLoop = (): void => {
    if (!this.running) return;

    const now = performance.now();
    const dt = (now - this.lastTime) / 1000;
    this.lastTime = now;

    this.update(dt);
    this.render();

    requestAnimationFrame(this.gameLoop);
  };

  private update(dt: number): void {
    // interpolate tanks
    for (const tank of this.tanks.values()) {
      tank.x += (tank.targetX - tank.x) * Math.min(1, dt * 15);
      tank.y += (tank.targetY - tank.y) * Math.min(1, dt * 15);

      // angle interpolation
      let angleDiff = tank.targetAngle - tank.angle;
      while (angleDiff > Math.PI) angleDiff -= Math.PI * 2;
      while (angleDiff < -Math.PI) angleDiff += Math.PI * 2;
      tank.angle += angleDiff * Math.min(1, dt * 15);

      // barrel recoil decay
      if (tank.barrelRecoil > 0) tank.barrelRecoil = Math.max(0, tank.barrelRecoil - dt * 2); // 0.2s
    }

    this.updateDeathEffects(dt);

    for (const [id, timer] of this.shapeHitTimers) {
      const newTimer = timer - dt;
      if (newTimer <= 0) {
        this.shapeHitTimers.delete(id);
      } else {
        this.shapeHitTimers.set(id, newTimer);
      }
    }

    // camera follows tank
    const localTank = this.localPlayerId ? this.tanks.get(this.localPlayerId) : null;
    if (localTank) {
      this.camera.follow(localTank.x, localTank.y, localTank.radius);

      let moveX = 0;
      let moveY = 0;
      if (this.keys.has('KeyW') || this.keys.has('ArrowUp')) moveY -= 1;
      if (this.keys.has('KeyS') || this.keys.has('ArrowDown')) moveY += 1;
      if (this.keys.has('KeyA') || this.keys.has('ArrowLeft')) moveX -= 1;
      if (this.keys.has('KeyD') || this.keys.has('ArrowRight')) moveX += 1;

      const worldPos = this.camera.screenToWorld(this.mouseX, this.mouseY);
      const targetAngle = Math.atan2(worldPos.y - localTank.y, worldPos.x - localTank.x);

      this.connection.sendInput(moveX, moveY, targetAngle, this.mouseDown);
    }
  }

  private render(): void {
    const ctx = this.ctx;

    ctx.fillStyle = '#CDCDCD';
    ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);

    if (this.showJoinScreen) {
      this.renderJoinScreen();
      return;
    }

    this.renderGrid();
    this.renderWorldBounds();
    this.renderShapes();
    this.renderBullets();
    this.renderTanks();
    this.renderDeathEffects();

    if (this.deathInfo) {
      this.renderDeathScreen();
      return;
    }

    this.renderUI();
  }

  private renderGrid(): void {
    const ctx = this.ctx;
    const bounds = this.camera.getVisibleBounds();

    ctx.strokeStyle = 'rgba(0, 0, 0, 0.1)';
    ctx.lineWidth = 1;

    const startX = Math.floor(bounds.left / GRID_SIZE) * GRID_SIZE;
    const startY = Math.floor(bounds.top / GRID_SIZE) * GRID_SIZE;

    for (let x = startX; x <= bounds.right; x += GRID_SIZE) {
      const screen = this.camera.worldToScreen(x, 0);
      ctx.beginPath();
      ctx.moveTo(screen.x, 0);
      ctx.lineTo(screen.x, this.canvas.height);
      ctx.stroke();
    }

    for (let y = startY; y <= bounds.bottom; y += GRID_SIZE) {
      const screen = this.camera.worldToScreen(0, y);
      ctx.beginPath();
      ctx.moveTo(0, screen.y);
      ctx.lineTo(this.canvas.width, screen.y);
      ctx.stroke();
    }
  }

  private renderWorldBounds(): void {
    const ctx = this.ctx;
    const topLeft = this.camera.worldToScreen(0, 0);
    const bottomRight = this.camera.worldToScreen(this.worldSize, this.worldSize);

    ctx.fillStyle = 'rgba(0, 0, 0, 0.2)';

    // top
    ctx.fillRect(0, 0, this.canvas.width, Math.max(0, topLeft.y));
    // bottom
    ctx.fillRect(0, bottomRight.y, this.canvas.width, this.canvas.height - bottomRight.y);
    // left
    ctx.fillRect(0, topLeft.y, Math.max(0, topLeft.x), bottomRight.y - topLeft.y);
    // right
    ctx.fillRect(bottomRight.x, topLeft.y, this.canvas.width - bottomRight.x, bottomRight.y - topLeft.y);
  }

  private renderShapes(): void {
    const ctx = this.ctx;

    for (const shape of this.shapes.values()) {
      const screen = this.camera.worldToScreen(shape.x, shape.y);
      const screenRadius = shape.radius * this.camera.scale;

      ctx.save();
      ctx.translate(screen.x, screen.y);
      ctx.rotate(shape.angle);

      // draw shape
      ctx.beginPath();
      if (shape.shapeType === ShapeType.Square) {
        const half = screenRadius * 0.8;
        ctx.rect(-half, -half, half * 2, half * 2);
      } else if (shape.shapeType === ShapeType.Triangle) {
        for (let i = 0; i < 3; i++) {
          const angle = (i * Math.PI * 2) / 3 - Math.PI / 2;
          const x = Math.cos(angle) * screenRadius;
          const y = Math.sin(angle) * screenRadius;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.closePath();
      } else {
        // pentagon
        for (let i = 0; i < 5; i++) {
          const angle = (i * Math.PI * 2) / 5 - Math.PI / 2;
          const x = Math.cos(angle) * screenRadius;
          const y = Math.sin(angle) * screenRadius;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.closePath();
      }

      // fill and stroke
      const hitTimer = this.shapeHitTimers.get(shape.id);
      if (hitTimer !== undefined) {
        const flashIntensity = hitTimer / 0.2;
        ctx.fillStyle = this.blendColorToRed(shape.color, flashIntensity * 0.7);
      } else {
        ctx.fillStyle = shape.color;
      }
      ctx.fill();
      ctx.strokeStyle = this.darkenColor(shape.color, 0.3);
      ctx.lineWidth = 4;
      ctx.stroke();

      ctx.restore();

      if (shape.health < shape.maxHealth) {
        this.renderHealthBar(
          screen.x,
          screen.y - screenRadius - 8,
          screenRadius * 2,
          4,
          shape.health / shape.maxHealth,
          '#00FF00'
        );
      }
    }
  }

  private renderBullets(): void {
    const ctx = this.ctx;

    for (const bullet of this.bullets.values()) {
      const screen = this.camera.worldToScreen(bullet.x, bullet.y);
      const screenRadius = bullet.radius * this.camera.scale;

      ctx.beginPath();
      ctx.arc(screen.x, screen.y, screenRadius, 0, Math.PI * 2);
      ctx.fillStyle = bullet.color;
      ctx.fill();
      ctx.strokeStyle = this.darkenColor(bullet.color, 0.3);
      ctx.lineWidth = 4;
      ctx.stroke();
    }
  }

  private renderTanks(): void {
    const ctx = this.ctx;

    for (const tank of this.tanks.values()) {
      const screen = this.camera.worldToScreen(tank.x, tank.y);
      const screenRadius = tank.radius * this.camera.scale;
      const isLocal = tank.id === this.localPlayerId;

      ctx.save();
      ctx.translate(screen.x, screen.y);

      // draw barrel
      const barrelLength = screenRadius * 1.9;
      const barrelWidth = screenRadius * 0.75;
      const recoilOffset = tank.barrelRecoil * screenRadius * 0.4;
      ctx.save();
      ctx.rotate(tank.angle);
      ctx.fillStyle = '#999999';
      ctx.strokeStyle = '#777777';
      ctx.lineWidth = 4;

      // recoil
      ctx.fillRect(-recoilOffset, -barrelWidth / 2, barrelLength, barrelWidth);
      ctx.strokeRect(-recoilOffset, -barrelWidth / 2, barrelLength, barrelWidth);
      ctx.restore();

      // tank body
      ctx.beginPath();
      ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
      ctx.fillStyle = tank.color;
      ctx.fill();
      ctx.strokeStyle = this.darkenColor(tank.color, 0.3);
      ctx.lineWidth = 4;
      ctx.stroke();

      ctx.restore();

      // health bar
      if (tank.health < tank.maxHealth) {
        this.renderHealthBar(
          screen.x,
          screen.y - screenRadius - 10,
          screenRadius * 2.5,
          6,
          tank.health / tank.maxHealth,
          '#00FF00'
        );
      }

      // level badge
      //   ctx.fillStyle = '#000';
      //   ctx.font = `bold ${12 * this.camera.scale}px Arial`;
      //   ctx.textAlign = 'center';
      //   ctx.textBaseline = 'middle';
      //   ctx.fillText(`${tank.level}`, screen.x, screen.y);

      if (isLocal) {
        ctx.fillStyle = '#333';
        ctx.font = '14px Arial';
        ctx.fillText(this.playerName, screen.x, screen.y + screenRadius + 15);
      }
    }
  }

  private renderHealthBar(x: number, y: number, width: number, height: number, percent: number, color: string): void {
    const ctx = this.ctx;
    const clampedPercent = Math.max(0, Math.min(1, percent));

    // bg
    ctx.fillStyle = '#555';
    ctx.fillRect(x - width / 2, y, width, height);

    // fill
    ctx.fillStyle = color;
    ctx.fillRect(x - width / 2, y, width * clampedPercent, height);

    // border
    ctx.strokeStyle = '#333';
    ctx.lineWidth = 1;
    ctx.strokeRect(x - width / 2, y, width, height);
  }

  private renderJoinScreen(): void {
    const ctx = this.ctx;
    const centerX = this.canvas.width / 2;
    const centerY = this.canvas.height / 2;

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

  private renderDeathScreen(): void {
    if (!this.deathInfo) return;

    const ctx = this.ctx;
    const centerX = this.canvas.width / 2;
    const centerY = this.canvas.height / 2;

    ctx.fillStyle = 'rgba(180, 40, 40, 0.3)';
    ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);

    const panelWidth = 400;
    const panelHeight = 320;
    const panelX = centerX - panelWidth / 2;
    const panelY = centerY - panelHeight / 2;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.beginPath();
    ctx.roundRect(panelX + 5, panelY + 5, panelWidth, panelHeight, 15);
    ctx.fill();

    ctx.fillStyle = 'rgba(30, 30, 30, 0.95)';
    ctx.strokeStyle = '#e74c3c';
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.roundRect(panelX, panelY, panelWidth, panelHeight, 15);
    ctx.fill();
    ctx.stroke();

    ctx.font = '60px Arial';
    ctx.textAlign = 'center';
    ctx.fillText('!', centerX, panelY + 70);

    ctx.fillStyle = '#e74c3c';
    ctx.font = 'bold 42px Arial';
    ctx.fillText('YOU DIED', centerX, panelY + 120);

    ctx.fillStyle = '#aaa';
    ctx.font = '18px Arial';
    ctx.fillText('Killed by', centerX, panelY + 155);
    ctx.fillStyle = '#fff';
    ctx.font = 'bold 24px Arial';
    ctx.fillText(this.deathInfo.killerName, centerX, panelY + 185);

    const statY = panelY + 230;
    const statSpacing = 110;

    ctx.fillStyle = '#f1c40f';
    ctx.font = 'bold 28px Arial';
    ctx.fillText(`${this.deathInfo.level}`, centerX - statSpacing, statY);
    ctx.fillStyle = '#888';
    ctx.font = '14px Arial';
    ctx.fillText('LEVEL', centerX - statSpacing, statY + 20);

    ctx.fillStyle = '#3498db';
    ctx.font = 'bold 28px Arial';
    ctx.fillText(`${this.deathInfo.score.toLocaleString()}`, centerX, statY);
    ctx.fillStyle = '#888';
    ctx.font = '14px Arial';
    ctx.fillText('SCORE', centerX, statY + 20);

    ctx.fillStyle = '#e74c3c';
    ctx.font = 'bold 28px Arial';
    ctx.fillText(`${this.deathInfo.kills}`, centerX + statSpacing, statY);
    ctx.fillStyle = '#888';
    ctx.font = '14px Arial';
    ctx.fillText('KILLS', centerX + statSpacing, statY + 20);

    const btnWidth = 200;
    const btnHeight = 45;
    const btnX = centerX - btnWidth / 2;
    const btnY = panelY + panelHeight - 60;

    ctx.fillStyle = '#2ecc71';
    ctx.beginPath();
    ctx.roundRect(btnX, btnY, btnWidth, btnHeight, 8);
    ctx.fill();

    ctx.fillStyle = '#fff';
    ctx.font = 'bold 18px Arial';
    ctx.fillText('Press ENTER to respawn', centerX, btnY + 30);
  }

  private renderUI(): void {
    const ctx = this.ctx;
    const localTank = this.localPlayerId ? this.tanks.get(this.localPlayerId) : null;

    // ping
    ctx.fillStyle = '#333';
    ctx.font = '14px monospace';
    ctx.textAlign = 'left';
    ctx.fillText(`Ping: ${this.latency}ms`, 10, 25);
    ctx.fillText(`Tanks: ${this.tanks.size}`, 10, 45);

    if (localTank) {
      this.renderXPBar(localTank);
      if (localTank.statPoints > 0) this.renderStatPanel(localTank);
    }

    this.renderLeaderboard();
  }

  private renderXPBar(tank: Tank): void {
    const ctx = this.ctx;
    const barWidth = 300;
    const barHeight = 20;
    const x = (this.canvas.width - barWidth) / 2;
    const y = this.canvas.height - 50;

    const xpForLevel = tank.level * tank.level * 10;
    const percent = Math.min(1, tank.xp / xpForLevel);

    ctx.fillStyle = '#444';
    ctx.fillRect(x, y, barWidth, barHeight);

    ctx.fillStyle = '#FFD700';
    ctx.fillRect(x, y, barWidth * percent, barHeight);

    ctx.strokeStyle = '#222';
    ctx.lineWidth = 2;
    ctx.strokeRect(x, y, barWidth, barHeight);

    ctx.fillStyle = '#fff';
    ctx.font = 'bold 14px Arial';
    ctx.textAlign = 'center';
    ctx.fillText(`Level ${tank.level}`, this.canvas.width / 2, y + 15);
  }

  private renderStatPanel(tank: Tank): void {
    const ctx = this.ctx;
    const panelX = 10;
    const panelY = 80;
    const lineHeight = 22;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
    ctx.fillRect(panelX, panelY, 200, lineHeight * 10);

    ctx.fillStyle = '#FFD700';
    ctx.font = 'bold 14px Arial';
    ctx.textAlign = 'left';
    ctx.fillText(`Stat Points: ${tank.statPoints}`, panelX + 10, panelY + 20);

    ctx.font = '12px Arial';
    ctx.fillStyle = '#fff';
    for (let i = 0; i < STAT_NAMES.length; i++) {
      ctx.fillText(`[${i + 1}] ${STAT_NAMES[i]}`, panelX + 10, panelY + 45 + i * lineHeight);
    }
  }

  private renderLeaderboard(): void {
    const ctx = this.ctx;
    const sortedTanks = [...this.tanks.values()]
      .sort((a, b) => b.level * 1000 + b.xp - (a.level * 1000 + a.xp))
      .slice(0, 10);

    const x = this.canvas.width - 180;
    const y = 20;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.fillRect(x - 10, y - 10, 180, 30 + sortedTanks.length * 22);

    ctx.fillStyle = '#fff';
    ctx.font = 'bold 14px Arial';
    ctx.textAlign = 'left';
    ctx.fillText('Leaderboard', x, y + 8);

    ctx.font = '12px Arial';
    sortedTanks.forEach((tank, i) => {
      const isLocal = tank.id === this.localPlayerId;
      ctx.fillStyle = isLocal ? '#FFD700' : '#fff';
      ctx.fillText(`${i + 1}. Lv.${tank.level}`, x, y + 30 + i * 22);
    });
  }

  private createDeathEffect(
    x: number,
    y: number,
    radius: number,
    color: string,
    type: 'tank' | 'bullet' | 'shape',
    shapeType?: number,
    angle: number = 0
  ): void {
    const maxLifetime = type === 'bullet' ? 0.15 : 0.3;
    this.deathEffects.push({
      x,
      y,
      radius,
      color,
      type,
      shapeType,
      angle,
      alpha: 1,
      scale: 1,
      lifetime: 0,
      maxLifetime,
    });
  }

  private updateDeathEffects(dt: number): void {
    for (let i = this.deathEffects.length - 1; i >= 0; i--) {
      const effect = this.deathEffects[i];
      effect.lifetime += dt;

      const progress = effect.lifetime / effect.maxLifetime;
      effect.alpha = 1 - progress;
      effect.scale = 1 + progress * 0.5;

      if (effect.lifetime >= effect.maxLifetime) this.deathEffects.splice(i, 1);
    }
  }

  private renderDeathEffects(): void {
    const ctx = this.ctx;

    for (const effect of this.deathEffects) {
      const screen = this.camera.worldToScreen(effect.x, effect.y);
      const screenRadius = effect.radius * this.camera.scale * effect.scale;

      ctx.save();
      ctx.globalAlpha = effect.alpha;
      ctx.translate(screen.x, screen.y);

      if (effect.type === 'bullet') {
        // circle
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
      } else if (effect.type === 'shape') {
        ctx.rotate(effect.angle);
        ctx.beginPath();

        if (effect.shapeType === ShapeType.Square) {
          const half = screenRadius * 0.8;
          ctx.rect(-half, -half, half * 2, half * 2);
        } else if (effect.shapeType === ShapeType.Triangle) {
          for (let i = 0; i < 3; i++) {
            const angle = (i * 2 * Math.PI) / 3 - Math.PI / 2;
            const x = Math.cos(angle) * screenRadius;
            const y = Math.sin(angle) * screenRadius;
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.closePath();
        } else if (effect.shapeType === ShapeType.Pentagon) {
          for (let i = 0; i < 5; i++) {
            const angle = (i * 2 * Math.PI) / 5 - Math.PI / 2;
            const x = Math.cos(angle) * screenRadius;
            const y = Math.sin(angle) * screenRadius;
            if (i === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.closePath();
        }

        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = this.darkenColor(effect.color, 0.3);
        ctx.lineWidth = 3;
        ctx.stroke();
      } else if (effect.type === 'tank') {
        // tank body
        ctx.beginPath();
        ctx.arc(0, 0, screenRadius, 0, Math.PI * 2);
        ctx.fillStyle = effect.color;
        ctx.fill();
        ctx.strokeStyle = this.darkenColor(effect.color, 0.3);
        ctx.lineWidth = 3;
        ctx.stroke();
      }

      ctx.restore();
    }
  }

  private darkenColor(hex: string, amount: number): string {
    const num = parseInt(hex.replace('#', ''), 16);
    const r = Math.max(0, (num >> 16) - Math.floor(255 * amount));
    const g = Math.max(0, ((num >> 8) & 0xff) - Math.floor(255 * amount));
    const b = Math.max(0, (num & 0xff) - Math.floor(255 * amount));
    return `#${((r << 16) | (g << 8) | b).toString(16).padStart(6, '0')}`;
  }

  private blendColorToRed(hex: string, intensity: number): string {
    const num = parseInt(hex.replace('#', ''), 16);
    const r = (num >> 16) & 0xff;
    const g = (num >> 8) & 0xff;
    const b = num & 0xff;

    const newR = Math.round(r + (255 - r) * intensity);
    const newG = Math.round(g * (1 - intensity));
    const newB = Math.round(b * (1 - intensity));

    return `#${((newR << 16) | (newG << 8) | newB).toString(16).padStart(6, '0')}`;
  }

  stop(): void {
    this.running = false;
    this.connection.disconnect();
  }
}
