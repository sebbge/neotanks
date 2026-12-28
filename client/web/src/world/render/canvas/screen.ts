import {Vec2} from '@/types';

const MAX_TOUCH_DENSITY = 2;

export class Screen {
  public width = 0;
  public height = 0;
  public density = 1;
  public touch = matchMedia('(pointer: coarse)').matches;
  private baseDPR: number;

  constructor(private canvas: HTMLCanvasElement) {
    this.baseDPR = this.detectBaseDPR();

    this.setupZoomListeners();
    this.fit();
  }

  public at(clientX: number, clientY: number): Vec2 {
    return new Vec2(clientX * this.density, clientY * this.density);
  }

  public windowScale(): number {
    return Math.max(this.height / 1080, this.width / 1920);
  }

  // zoom
  private setupZoomListeners(): void {
    window.addEventListener('resize', () => this.fit());

    const media = window.matchMedia?.(`(resolution: ${window.devicePixelRatio}dppx)`);
    media?.addEventListener('change', () => this.fit());

    setInterval(() => this.fit(), 500);
  }

  private fit(): void {
    const density = this.touch ? Math.min(window.devicePixelRatio, MAX_TOUCH_DENSITY) : this.getAbsoluteBrowserZoom();
    const width = Math.round(window.innerWidth * density);
    const height = Math.round(window.innerHeight * density);
    if (density === this.density && width === this.width && height === this.height) return;

    this.density = density;
    this.width = width;
    this.height = height;

    this.canvas.style.transform = `scale(${1 / density})`;
    this.canvas.style.transformOrigin = 'top left';
    this.canvas.width = width;
    this.canvas.height = height;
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
