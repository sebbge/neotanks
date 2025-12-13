export class Camera {
  x = 0;
  y = 0;
  scale = 1;
  targetScale = 1;

  private screenWidth: number;
  private screenHeight: number;
  private smoothing = 0.1;

  constructor(screenWidth: number, screenHeight: number) {
    this.screenWidth = screenWidth;
    this.screenHeight = screenHeight;
  }

  resize(width: number, height: number): void {
    this.screenWidth = width;
    this.screenHeight = height;
  }

  follow(targetX: number, targetY: number, targetRadius: number): void {
    this.x += (targetX - this.x) * this.smoothing;
    this.y += (targetY - this.y) * this.smoothing;

    this.targetScale = Math.max(0.5, Math.min(1, 50 / targetRadius));
    this.scale += (this.targetScale - this.scale) * 0.05;
  }

  worldToScreen(worldX: number, worldY: number): {x: number; y: number} {
    return {
      x: (worldX - this.x) * this.scale + this.screenWidth / 2,
      y: (worldY - this.y) * this.scale + this.screenHeight / 2,
    };
  }

  screenToWorld(screenX: number, screenY: number): {x: number; y: number} {
    return {
      x: (screenX - this.screenWidth / 2) / this.scale + this.x,
      y: (screenY - this.screenHeight / 2) / this.scale + this.y,
    };
  }

  getVisibleBounds(): {left: number; right: number; top: number; bottom: number} {
    const halfWidth = this.screenWidth / 2 / this.scale;
    const halfHeight = this.screenHeight / 2 / this.scale;

    return {
      left: this.x - halfWidth,
      right: this.x + halfWidth,
      top: this.y - halfHeight,
      bottom: this.y + halfHeight,
    };
  }
}
