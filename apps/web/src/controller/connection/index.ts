type Handler = (data: ArrayBuffer) => void;
export class Connection {
  private ws: WebSocket | null = null;
  private url: string;
  private handle: Handler;

  private connected = false;
  private readonly maxAttempts = 5;
  private attempts = 0;

  constructor(url: string, handler: Handler) {
    this.url = url;
    this.handle = handler;
  }

  public isConnected(): boolean {
    return this.connected;
  }

  public async connect(): Promise<boolean> {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(this.url);
      this.ws.binaryType = 'arraybuffer';

      let settled = false;

      this.ws.onopen = () => {
        if (settled) return;
        settled = true;

        this.connected = true;
        this.attempts = 0;
        resolve(true);
      };

      this.ws.onmessage = (event) => {
        if (event.data instanceof ArrayBuffer) this.handle(event.data);
      };

      this.ws.onclose = () => {
        this.connected = false;
        if (!settled) {
          settled = true;
          reject(new Error('Connection closed before open'));
        }
        this.reconnect();
      };

      this.ws.onerror = (error) => {
        if (settled) return;
        settled = true;
        reject(error);
      };
    });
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

  public disconnect(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
  }
}
