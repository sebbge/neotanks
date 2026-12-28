import {Vec2} from '@/types';

import {SYNC_BASE_FOV, SYNC_READY_FOV} from '@/index';
export class Camera {
  private canvas: HTMLCanvasElement;

  private pos: Vec2 = Vec2.zero();
  private screenSize: Vec2 = Vec2.zero();

  private scale = SYNC_READY_FOV;
  private tScale = SYNC_READY_FOV;
  private baseDPR: number;
  private currentZoom: number = 1;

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

  public lineWidth(px: number = 8): number {
    return px * this.getScale();
  }

  public getScale(): number {
    return this.scale;
  }

  public follow(dt: number, pos: Vec2, fov: number = SYNC_BASE_FOV, smooth?: number): void {
    let s: number;

    if (smooth !== undefined) s = Math.min(Math.max(smooth, 0), 1) || 1;
    else {
      const dx = pos.x - this.pos.x;
      const dy = pos.y - this.pos.y;
      const dist = Math.hypot(dx, dy);

      if (dist > 1000) s = 1;
      else {
        const SMOOTH_RATE = 15;
        s = 1 - Math.exp(-SMOOTH_RATE * dt);
      }
    }

    this.pos.x += (pos.x - this.pos.x) * s;
    this.pos.y += (pos.y - this.pos.y) * s;

    const ZOOM_RATE = 3;
    this.tScale = fov * this.windowScale();

    this.scale += (this.tScale - this.scale) * (1 - Math.exp(-ZOOM_RATE * dt));
  }

  private windowScale(): number {
    return Math.max(this.screenSize.y / 1080, this.screenSize.x / 1920);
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

  public worldToScreen(worldPos: Vec2): Vec2 {
    return {
      x: (worldPos.x - this.pos.x) * this.scale + this.screenSize.x * 0.5,
      y: (worldPos.y - this.pos.y) * this.scale + this.screenSize.y * 0.5,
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
      if (Math.abs(this.getAbsoluteBrowserZoom() - this.currentZoom) > 0.01) this.compensateZoom();
    }, 500);
  }

  private compensateZoom(): void {
    const absoluteZoom = this.getAbsoluteBrowserZoom();
    this.currentZoom = absoluteZoom;

    const compensationScale = 1 / absoluteZoom;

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

    const common = [1, 1.25, 1.5, 2, 2.5, 3, 4];
    const zoomLevels = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5];

    let bestMatch = {baseDPR: 1, zoom: 1, diff: Math.abs(dpr - 1)};

    for (const baseDPR of common) {
      for (const zoom of zoomLevels) {
        const expectedDPR = baseDPR * zoom;
        const diff = Math.abs(dpr - expectedDPR);

        if (diff < bestMatch.diff) bestMatch = {baseDPR, zoom, diff};
      }
    }

    if (bestMatch.diff < 0.01) return bestMatch.baseDPR;

    let closestDPR = 1;
    let minDiff = Math.abs(dpr - 1);

    for (const commonDPR of common) {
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
