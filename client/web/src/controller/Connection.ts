import type {Bytes} from './Protocol/Wire';

type Handler = (data: ArrayBuffer) => void;
export class Connection {
  private ws: WebSocket | null = null;

  private attempts = 0;
  private retry: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private url: string,
    private handle: Handler
  ) {}

  public getUrl(): string {
    return this.url;
  }

  public setUrl(url: string) {
    this.url = url;
  }

  public isConnected(): boolean {
    return this.ws?.readyState === WebSocket.OPEN;
  }

  public async connect(): Promise<boolean> {
    clearTimeout(this.retry);
    return new Promise((resolve, reject) => {
      const ws = new WebSocket(this.url);
      ws.binaryType = 'arraybuffer';
      this.ws = ws;

      let settled = false;

      ws.onopen = () => {
        if (settled) return;
        settled = true;

        this.attempts = 0;
        resolve(true);
      };

      ws.onmessage = (event) => {
        if (event.data instanceof ArrayBuffer) this.handle(event.data);
      };

      ws.onclose = () => {
        if (!settled) {
          settled = true;
          reject(new Error('Connection closed before open'));
        }
        if (this.ws === ws) this.reconnect();
      };

      ws.onerror = (error) => {
        if (settled) return;
        settled = true;
        reject(error);
      };
    });
  }

  private reconnect(): void {
    this.attempts++;
    this.retry = setTimeout(() => this.connect().catch(() => {}), 3000);
  }

  public send(data: Bytes): boolean {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(data);
      return true;
    }
    return false;
  }

  public disconnect(): void {
    this.ws?.close();
  }
}
