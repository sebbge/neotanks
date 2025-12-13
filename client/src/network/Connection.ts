import {Protocol} from './Protocol';
import {MessageType} from '../types';

type MessageHandler = (type: number, payload: unknown) => void;

export class Connection {
  private ws: WebSocket | null = null;
  private url: string;
  private onMessage: MessageHandler;
  private reconnectAttempts = 0;
  private maxReconnectAttempts = 5;
  private pingInterval: number | null = null;

  public connected = false;
  public latency = 0;

  constructor(url: string, onMessage: MessageHandler) {
    this.url = url;
    this.onMessage = onMessage;
  }

  connect(): Promise<void> {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(this.url);
      this.ws.binaryType = 'arraybuffer';

      this.ws.onopen = () => {
        console.log('Connected to server');
        this.connected = true;
        this.reconnectAttempts = 0;
        this.startPing();
        resolve();
      };

      this.ws.onmessage = (event) => {
        if (event.data instanceof ArrayBuffer) {
          const decoded = Protocol.decode(event.data);
          if (decoded) {
            if (decoded.type === MessageType.Pong) {
              this.latency = (decoded.payload as {latency: number}).latency;
            }
            this.onMessage(decoded.type, decoded.payload);
          }
        }
      };

      this.ws.onclose = () => {
        console.log('Disconnected from server');
        this.connected = false;
        this.stopPing();
        this.attemptReconnect();

        // debug
        window.location.reload();
      };

      this.ws.onerror = (error) => {
        console.error('WebSocket error:', error);
        reject(error);
      };
    });
  }

  private startPing(): void {
    this.pingInterval = window.setInterval(() => {
      this.send(Protocol.encodePing());
    }, 1000);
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
      console.log(`Reconnecting in ${delay}ms...`);
      setTimeout(() => this.connect(), delay);
    }
  }

  send(data: ArrayBuffer): void {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(data);
    }
  }

  join(name: string): void {
    this.send(Protocol.encodeJoin(name));
  }

  sendInput(moveX: number, moveY: number, targetAngle: number, shooting: boolean): void {
    this.send(Protocol.encodeInput(moveX, moveY, targetAngle, shooting));
  }

  upgradeStat(statIndex: number): void {
    this.send(Protocol.encodeUpgrade(statIndex));
  }

  disconnect(): void {
    this.stopPing();
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
  }
}
