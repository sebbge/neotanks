type Handler = (data: ArrayBuffer) => void;
export class Connection {
  private ws: WebSocket | null = null;

  private connected = false;
  private attempts = 0;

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
    return this.connected;
  }

  public async connect(): Promise<boolean> {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(this.url);
      window.__test = this.ws; //DEBUG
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
    this.attempts++;
    setTimeout(() => this.connect().catch(() => {}), 3000);
  }

  public send(data: ArrayBufferLike): boolean {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(data);
      return true;
    }
    return false;
  }

  public sendText(text: string): boolean {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(text);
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
