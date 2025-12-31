import {MessageType, Protocol} from '@/protocol';
import type {Payload} from '@/protocol/input/types';
import type {Input} from '@/protocol/output/types';

type Handler = (type: number, payload: Payload) => void;

export class Connection {
  private ws: WebSocket | null = null;
  public protocol: Protocol; //todo:privatize
  private url: string;
  private handle: Handler;
  public connected = false;

  private readonly maxAttempts = 5;
  private attempts = 0;
  public latency = 0;

  private pingInterval: number | null = null;
  private lastPing: number | null = null;

  private inputInterval = 33;
  private lastInput: Uint8Array | null = null;
  private lastInputSentAt = 0;

  private pendingInput: Uint8Array | null = null;
  private pendingInputTimer: number | null = null;

  constructor(url: string, handler: Handler) {
    this.protocol = new Protocol();
    this.url = url;
    this.handle = handler;
  }

  public async connect(): Promise<void> {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(this.url);
      this.ws.binaryType = 'arraybuffer';

      this.ws.onopen = () => {
        this.connected = true;
        this.attempts = 0;
        this.startPing();
        this.flushPendingInput();
        resolve();
      };

      this.ws.onmessage = (event) => {
        if (event.data instanceof ArrayBuffer) {
          const decoded = this.protocol.server.decode(event.data);
          if (decoded) {
            if (decoded.type === MessageType.Pong && this.lastPing != null) {
              this.latency = performance.now() - this.lastPing;
              this.lastPing = null;
            }
            this.handle(decoded.type, decoded.payload);
          }
        }
      };

      this.ws.onclose = () => {
        this.connected = false;
        this.stopPing();
        this.reconnect();
      };

      this.ws.onerror = (error) => reject(error);
    });
  }

  private startPing(): void {
    const sendPing = () => {
      const now = performance.now();
      const sent = this.send(this.protocol.client.ping());
      if (sent) this.lastPing = now;
    };

    sendPing();
    this.pingInterval = window.setInterval(sendPing, 1000);
  }

  private stopPing(): void {
    if (this.pingInterval) {
      clearInterval(this.pingInterval);
      this.pingInterval = null;
    }
  }

  private reconnect(): void {
    if (this.attempts < this.maxAttempts) {
      this.attempts++;
      const delay = Math.min(1000 * Math.pow(2, this.attempts), 10000);
      setTimeout(() => this.connect(), delay);
    }
  }

  public send(data: ArrayBuffer): boolean {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(data);
      return true;
    }
    return false;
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

      const sent = this.send(bytes.buffer as ArrayBuffer);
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

  // senders

  public input(payload: Input): void {
    const buf = this.protocol.client.input(payload);
    const bytes = new Uint8Array(buf);

    if (this.bytesEqual(bytes, this.pendingInput ?? this.lastInput)) return;

    this.pendingInput = bytes;
    this.flushPendingInput();
  }

  public disconnect(): void {
    this.stopPing();
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
  }
}
