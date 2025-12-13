import type {Vec2} from '@/types';

export class Camera {
  private canvas: HTMLCanvasElement;

  private pos: Vec2 = {x: 0, y: 0};
  private screenSize: Vec2 = {x: 0, y: 0};
  private smoothing = 0.1;

  // zoom
  private scale = 1;
  private targetScale = 1;
  private baseDPR: number;
  private currentBrowserZoom: number = 1;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.screenSize.x = window.innerWidth;
    this.screenSize.y = window.innerHeight;
    this.pos.x = this.screenSize.x / 2;
    this.pos.y = this.screenSize.y / 2;
    this.baseDPR = this.detectBaseDPR();

    this.setupZoomListeners();
    this.compensateZoom();
  }

  // camera
  public getScale(): number {
    return this.scale;
  }

  public follow(targetX: number, targetY: number, targetRadius: number, smooth: boolean = true): void {
    if (smooth) {
      this.pos.x += (targetX - this.pos.x) * this.smoothing;
      this.pos.y += (targetY - this.pos.y) * this.smoothing;
    } else {
      this.pos.x = targetX;
      this.pos.y = targetY;
    }
    this.targetScale = Math.max(0.5, Math.min(1, 50 / targetRadius));
    this.scale += (this.targetScale - this.scale) * 0.05;
  }

  public getBounds(): {left: number; right: number; top: number; bottom: number} {
    const halfWidth = this.screenSize.x / 2 / this.scale;
    const halfHeight = this.screenSize.y / 2 / this.scale;

    return {
      left: this.pos.x - halfWidth,
      right: this.pos.x + halfWidth,
      top: this.pos.y - halfHeight,
      bottom: this.pos.y + halfHeight,
    };
  }

  public worldToScreen(worldX: number, worldY: number): Vec2 {
    return {
      x: (worldX - this.pos.x) * this.scale + this.screenSize.x / 2,
      y: (worldY - this.pos.y) * this.scale + this.screenSize.y / 2,
    };
  }

  public screenToWorld(screenX: number, screenY: number): Vec2 {
    return {
      x: (screenX - this.screenSize.x / 2) / this.scale + this.pos.x,
      y: (screenY - this.screenSize.y / 2) / this.scale + this.pos.y,
    };
  }

  public screenToCanvas(screenX: number, screenY: number): Vec2 {
    const absoluteZoom = this.getAbsoluteBrowserZoom();
    return {
      x: screenX * absoluteZoom,
      y: screenY * absoluteZoom,
    };
  }

  // zoom
  private setupZoomListeners(): void {
    window.addEventListener('resize', () => this.compensateZoom());

    const media = window.matchMedia?.(`(resolution: ${window.devicePixelRatio}dppx)`);
    media?.addEventListener('change', () => this.compensateZoom());

    setInterval(() => {
      if (Math.abs(this.getAbsoluteBrowserZoom() - this.currentBrowserZoom) > 0.01) this.compensateZoom();
    }, 500);
  }

  private compensateZoom(): void {
    const absoluteZoom = this.getAbsoluteBrowserZoom();
    this.currentBrowserZoom = absoluteZoom;

    const compensationScale = 1 / absoluteZoom; // inverts

    this.canvas.style.transform = `scale(${compensationScale})`;
    this.canvas.style.transformOrigin = 'top left';

    const newWidth = Math.round(window.innerWidth * absoluteZoom);
    const newHeight = Math.round(window.innerHeight * absoluteZoom);

    this.canvas.width = newWidth;
    this.canvas.height = newHeight;
    this.screenSize.x = newWidth;
    this.screenSize.y = newHeight;
  }

  private detectBaseDPR(): number {
    const dpr = window.devicePixelRatio || 1;

    const commonDPRValues = [1, 1.25, 1.5, 2, 2.5, 3, 4];
    const zoomLevels = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5];

    let bestMatch = {baseDPR: 1, zoom: 1, diff: Math.abs(dpr - 1)};

    for (const baseDPR of commonDPRValues) {
      for (const zoom of zoomLevels) {
        const expectedDPR = baseDPR * zoom;
        const diff = Math.abs(dpr - expectedDPR);

        if (diff < bestMatch.diff) bestMatch = {baseDPR, zoom, diff};
      }
    }

    if (bestMatch.diff < 0.01) return bestMatch.baseDPR;

    let closestDPR = 1;
    let minDiff = Math.abs(dpr - 1);

    for (const commonDPR of commonDPRValues) {
      const diff = Math.abs(dpr - commonDPR);
      if (diff < minDiff) {
        minDiff = diff;
        closestDPR = commonDPR;
      }
    }

    return closestDPR;
  }

  private getAbsoluteBrowserZoom(): number {
    const currentDPR = window.devicePixelRatio || 1;
    return currentDPR / this.baseDPR;
  }
}
