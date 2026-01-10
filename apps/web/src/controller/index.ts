import {Game} from '@/game';
import {MessageType} from './protocol';
import type {Init, Delta, Death} from './protocol/input';
import type {Input} from './protocol/output';

import {Connection} from './connection';
import {Protocol} from './protocol';
export class Controller {
  private connection: Connection;
  private protocol: Protocol;
  public latency = 0;

  private pingInterval: number | null = null;
  private lastPing: number | null = null;

  private inputInterval = 33;
  private lastInput: Uint8Array | null = null;
  private lastInputSentAt = 0;

  private pendingInput: Uint8Array | null = null;
  private pendingInputTimer: number | null = null;

  constructor(game: Game, url: string) {
    this.connection = new Connection(url, (data) => this.onPacket(game, data));
    this.protocol = new Protocol();
  }

  private onPacket(game: Game, data: ArrayBuffer): void {
    const decoded = this.protocol.server.decode(data);
    if (!decoded) return;
    const {type, payload} = decoded;

    switch (type) {
      case MessageType.Pong: {
        if (this.lastPing != null) {
          this.latency = performance.now() - this.lastPing;
          this.lastPing = null;
        }
        break;
      }

      case MessageType.Init: {
        const {playerId, worldBounds, defs, world} = payload as Init;

        game.playerId = playerId;
        game.world.setBounds(worldBounds);
        game.world.setDefs(defs);
        game.world.update.applySnapshot(game.world.entities, world);
        game.state = 'playing';
        game.death = null;
        break;
      }

      case MessageType.Delta: {
        if (game.state !== 'playing') break;
        game.world.update.applyDelta(game.world.entities, payload as Delta);
        break;
      }

      case MessageType.PlayerLeft: {
        const {id} = payload as {id: number};
        game.world.entities.tanks.delete(id);
        break;
      }

      case MessageType.Death: {
        const death = payload as Death;

        if (death.victimId === game.playerId) {
          game.death = death;
          game.playerId = -1;
        }
        break;
      }
    }
  }

  public async connect() {
    const hasConnected = await this.connection.connect();
    if (hasConnected) this.startPing();
  }

  public isConnected(): boolean {
    return this.connection.isConnected();
  }

  private startPing(): void {
    const sendPing = () => {
      const now = performance.now();
      const sent = this.connection.send(this.protocol.client.ping());
      if (sent) this.lastPing = now;
    };

    sendPing();
    this.pingInterval = window.setInterval(sendPing, 1000);
  }

  public disconnect() {
    return this.connection.disconnect();
  }

  private stopPing(): void {
    if (this.pingInterval) {
      clearInterval(this.pingInterval);
      this.pingInterval = null;
    }
  }

  public joinGame(name: string) {
    this.connection.send(this.protocol.client.join({name}));
  }

  public upgradeStat(stat: number) {
    this.connection.send(this.protocol.client.upgrade({stat}));
  }

  // input
  public sendInput(input: Input) {
    const buf = this.protocol.client.input(input);
    const bytes = new Uint8Array(buf);

    if (this.bytesEqual(bytes, this.pendingInput ?? this.lastInput)) return;

    this.pendingInput = bytes;
    this.flushPendingInput();
  }

  private bytesEqual(a: Uint8Array, b: Uint8Array | null): boolean {
    if (!b) return false;
    if (a.byteLength !== b.byteLength) return false;
    for (let i = 0; i < a.byteLength; i++) {
      if (a[i] !== b[i]) return false;
    }
    return true;
  }

  private flushPendingInput(): void {
    if (!this.pendingInput) return;

    const now = performance.now();
    const elapsed = now - this.lastInputSentAt;
    const remaining = this.inputInterval - elapsed;

    if (remaining <= 0) {
      const bytes = this.pendingInput;
      this.pendingInput = null;
      if (this.pendingInputTimer) {
        clearTimeout(this.pendingInputTimer);
        this.pendingInputTimer = null;
      }

      if (this.bytesEqual(bytes, this.lastInput)) return;

      const sent = this.connection.send(bytes.buffer as ArrayBuffer);
      if (sent) {
        this.lastInput = bytes;
        this.lastInputSentAt = now;
      } else this.pendingInput = bytes;

      return;
    }

    if (this.pendingInputTimer == null) {
      this.pendingInputTimer = window.setTimeout(() => {
        this.pendingInputTimer = null;
        this.flushPendingInput();
      }, remaining);
    }
  }
}
