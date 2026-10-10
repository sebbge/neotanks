import type {Game} from '@/index';

import {Protocol} from './Protocol';
import {Connection} from './Connection';
export class Controller {
  private connection: Connection;
  private protocol: Protocol;
  public latency = 0;
  public avgPacketSize = 0;
  public tps = 0;

  private pingInterval: number | null = null;
  private lastPing: number | null = null;

  private inputInterval = 33;
  private lastInput: Uint8Array | null = null;
  private lastInputSentAt = 0;

  private pendingInput: Uint8Array | null = null;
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

  private onPacket(game: Game, data: ArrayBuffer): void {
    if (this.avgPacketSize === 0) this.avgPacketSize = data.byteLength;
    else if (data.byteLength > 20) this.avgPacketSize = this.avgPacketSize * 0.9 + data.byteLength * 0.1;

    const decoded = this.protocol.in.decode(data);
    if (!decoded) return;
    const {type, payload} = decoded;

    switch (type) {
      case Protocol.Packet.Input.Opcode.Pong: {
        if (this.lastPing != null) {
          this.latency = performance.now() - this.lastPing;
          this.lastPing = null;
        }
        const pong = payload as Protocol.Packet.Input.Pong;
        this.tps = pong.tps;
        game.p_pong(pong);
        break;
      }
      case Protocol.Packet.Input.Opcode.Welcome:
        return game.p_welcome(payload as Protocol.Packet.Input.Welcome);
      case Protocol.Packet.Input.Opcode.Delta:
        return game.p_delta(payload as Protocol.Packet.Input.Delta);
      case Protocol.Packet.Input.Opcode.PlayerJoined:
        return game.p_playerJoined(payload as Protocol.Packet.Input.PlayerJoined);
      case Protocol.Packet.Input.Opcode.PlayerLeft:
        return game.p_playerLeft(payload as Protocol.Packet.Input.PlayerLeft);
      case Protocol.Packet.Input.Opcode.Death:
        return game.p_death(payload as Protocol.Packet.Input.Death);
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
    this.connection.sendText(lobbyId);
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
    const buf = this.protocol.out.input(input);
    const bytes = new Uint8Array(buf);

    if (this.bytesEqual(bytes, this.pendingInput ?? this.lastInput)) return;

    this.pendingInput = bytes;
    this.flushPendingInput();
  }
  //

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
