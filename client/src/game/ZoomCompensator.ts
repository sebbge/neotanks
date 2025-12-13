export class ZoomCompensator {
  private canvas: HTMLCanvasElement;
  private baseZoom: number;
  private currentZoom: number = 1;
  private onResize: (width: number, height: number) => void;

  constructor(canvas: HTMLCanvasElement, onResize: (width: number, height: number) => void) {
    this.canvas = canvas;
    this.onResize = onResize;

    this.baseZoom = this.detectZoom();

    this.setupListeners();
    this.compensate();
  }

  private detectZoom(): number {
    const dpr = window.devicePixelRatio || 1;

    // const zoomFromWindow = window.outerWidth / window.innerWidth;

    return dpr;
  }

  private getRelativeZoom(): number {
    const currentZoom = this.detectZoom();
    return currentZoom / this.baseZoom;
  }

  private compensate(): void {
    const relativeZoom = this.getRelativeZoom();
    this.currentZoom = relativeZoom;

    const compensationScale = 1 / relativeZoom;

    this.canvas.style.transform = `scale(${compensationScale})`;
    this.canvas.style.transformOrigin = 'top left';

    const compensatedWidth = Math.round(window.innerWidth * relativeZoom);
    const compensatedHeight = Math.round(window.innerHeight * relativeZoom);

    this.canvas.width = compensatedWidth;
    this.canvas.height = compensatedHeight;

    this.onResize(compensatedWidth, compensatedHeight);

    console.log(`Zoom: ${(relativeZoom * 100).toFixed(0)}% | Canvas: ${compensatedWidth}x${compensatedHeight}`);
  }

  private setupListeners(): void {
    window.addEventListener('resize', () => {
      this.compensate();
    });

    if (window.matchMedia) {
      const mediaQuery = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);

      const handleZoomChange = () => {
        this.compensate();
      };

      if (mediaQuery.addEventListener) {
        mediaQuery.addEventListener('change', handleZoomChange);
      }
    }

    setInterval(() => {
      const newZoom = this.getRelativeZoom();
      if (Math.abs(newZoom - this.currentZoom) > 0.01) {
        this.compensate();
      }
    }, 500);
  }

  getLogicalSize(): {width: number; height: number} {
    return {
      width: this.canvas.width,
      height: this.canvas.height,
    };
  }

  screenToCanvas(screenX: number, screenY: number): {x: number; y: number} {
    const relativeZoom = this.getRelativeZoom();
    return {
      x: screenX * relativeZoom,
      y: screenY * relativeZoom,
    };
  }

  resetBaseZoom(): void {
    this.baseZoom = this.detectZoom();
    this.compensate();
  }

  getCurrentZoom(): number {
    return this.currentZoom;
  }
}
