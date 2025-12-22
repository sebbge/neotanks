import {Protocol, MessageType} from './Protocol';
import type {InputPayload} from './payloads';

type Handler = (type: number, payload: unknown) => void;

export class Connection {
  private ws: WebSocket | null = null;

  private url: string;
  private handle: Handler;

  private reconnectAttempts = 0;
  private maxReconnectAttempts = 5;
  private pingInterval: number | null = null;

  public connected = false;
  public latency = 0;

  constructor(url: string, handler: Handler) {
    this.url = url;
    this.handle = handler;
  }

  public async connect(): Promise<void> {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(this.url);
      this.ws.binaryType = 'arraybuffer';

      this.ws.onopen = () => {
        this.connected = true;
        this.reconnectAttempts = 0;
        this.startPing();
        resolve();
      };

      this.ws.onmessage = (event) => {
        if (event.data instanceof ArrayBuffer) {
          const decoded = Protocol.decode(event.data);
          if (decoded) {
            if (decoded.type === MessageType.Pong) this.latency = (decoded.payload as {latency: number}).latency;
            this.handle(decoded.type, decoded.payload);
          }
        }
      };

      this.ws.onclose = () => {
        if (this.connected) window.location.reload();
        this.connected = false;
        this.stopPing();
        this.attemptReconnect();

        // debug
      };

      this.ws.onerror = (error) => reject(error);
    });
  }

  private startPing(): void {
    this.pingInterval = window.setInterval(() => this.send(Protocol.encodePing()), 1000);
  }

  private stopPing(): void {
    if (this.pingInterval) {
      clearInterval(this.pingInterval);
      this.pingInterval = null;
    }
  }

  private attemptReconnect(): void {
    if (this.reconnectAttempts < this.maxReconnectAttempts) {
      this.reconnectAttempts++;
      const delay = Math.min(1000 * Math.pow(2, this.reconnectAttempts), 10000);
      setTimeout(() => this.connect(), delay);
    }
  }

  private send(data: ArrayBuffer): void {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) this.ws.send(data);
  }

  public join(name: string): void {
    this.send(Protocol.encodeJoin(name));
  }

  public sendInput(payload: InputPayload): void {
    this.send(Protocol.encodeInput(payload.moveX, payload.moveY, payload.targetAngle, payload.shooting));
  }

  public upgradeStat(statIndex: number): void {
    this.send(Protocol.encodeUpgrade(statIndex));
  }

  public disconnect(): void {
    this.stopPing();
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
  }
}

export {MessageType};
export type {InputPayload};
