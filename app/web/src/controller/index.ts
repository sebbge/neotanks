import type {Game} from '@/index';

import {Protocol, type Bytes} from './Protocol';
import {Connection} from './Connection';
export class Controller {
  private connection: Connection;
  private protocol: Protocol;
  public latency = 0;
  public avgPacketSize = 0;
  public bytesPerSec = 0;
  public tps = 0;

  private windowBytes = 0;
  private windowStart = performance.now();

  private pingInterval: number | null = null;
  private lastPing: number | null = null;

  private inputInterval = 40;
  private lastInput: Bytes | null = null;
  private lastInputSentAt = 0;

  private pendingInput: Bytes | null = null;
  private pendingInputTimer: number | null = null;

  constructor(private game: Game) {
    this.connection = new Connection('', (data) => this.onPacket(game, data));
    this.protocol = new Protocol();
  }

  public getUrl(): string {
    return this.connection.getUrl();
  }

  public setUrl(url: string) {
    this.connection.setUrl(url);
  }

  public setTickRate(rate: number) {
    this.inputInterval = 1000 / Math.max(1, rate);
  }

  private onPacket(game: Game, data: ArrayBuffer): void {
    const now = performance.now();
    this.windowBytes += data.byteLength;
    if (now - this.windowStart >= 1000) {
      this.bytesPerSec = (this.windowBytes * 1000) / (now - this.windowStart);
      this.windowBytes = 0;
      this.windowStart = now;
    }

    let decoded: ReturnType<Protocol['in']['decode']>;
    try {
      decoded = this.protocol.in.decode(data, game.sink());
    } catch (e) {
      console.error('Protocol error, reconnecting', e);
      this.connection.disconnect();
      return;
    }

    if (!decoded) {
      this.avgPacketSize =
        this.avgPacketSize === 0 ? data.byteLength : this.avgPacketSize * 0.95 + data.byteLength * 0.05;
      return;
    }

    switch (decoded.type) {
      case Protocol.Packet.Input.Opcode.Pong:
        if (this.lastPing != null) {
          this.latency = now - this.lastPing;
          this.lastPing = null;
        }
        this.tps = decoded.payload.tps;
        return;
      case Protocol.Packet.Input.Opcode.Welcome:
        this.setTickRate(decoded.payload.tickRate);
        return game.p_welcome(decoded.payload);
      case Protocol.Packet.Input.Opcode.Death:
        return game.p_death(decoded.payload);
      case Protocol.Packet.Input.Opcode.Leaderboard:
        return game.p_leaderboard(decoded.payload);
      case Protocol.Packet.Input.Opcode.Bases:
        return game.p_bases(decoded.payload);
      case Protocol.Packet.Input.Opcode.Notify:
        return game.p_notify(decoded.payload);
      case Protocol.Packet.Input.Opcode.Error:
        console.warn('Server error:', decoded.payload.message);
        return;
    }
  }

  public isConnected(): boolean {
    return this.connection.isConnected();
  }

  public async connect() {
    if (this.pingInterval) clearInterval(this.pingInterval);

    const hasConnected = await this.connection.connect();
    if (hasConnected) {
      const sendPing = () => {
        const now = performance.now();
        const sent = this.connection.send(this.protocol.out.ping());
        if (sent) this.lastPing = now;
      };

      sendPing();
      this.pingInterval = window.setInterval(sendPing, 1000);
    }
  }

  public disconnect() {
    if (this.pingInterval) {
      clearInterval(this.pingInterval);
      this.pingInterval = null;
    }
    return this.connection.disconnect();
  }

  // output
  public switchLobby(lobbyId: string) {
    this.connection.send(this.protocol.out.lobby({id: lobbyId}));
  }

  public joinGame(name: string) {
    this.connection.send(this.protocol.out.join({name}));
  }

  public upgradeStat(stat: number) {
    this.connection.send(this.protocol.out.upgrade({stat}));
  }

  public evolve(mid: number) {
    this.connection.send(this.protocol.out.evolve({mid: mid}));
  }

  public input(input: Protocol.Packet.Output.Input) {
    const bytes = this.protocol.out.input(input);

    if (this.bytesEqual(bytes, this.pendingInput ?? this.lastInput)) return;

    this.pendingInput = bytes;
    this.flushPendingInput();
  }
  //

  private bytesEqual(a: Bytes, b: Bytes | null): boolean {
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

      const sent = this.connection.send(bytes);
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
