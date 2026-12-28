import {Vec2} from '@/types';

import {SYNC_BASE_FOV, SYNC_READY_FOV} from '@/index';
import type {Screen} from './screen';
export class Camera {
  private pos: Vec2;

  private scale = SYNC_READY_FOV;
  private tScale = SYNC_READY_FOV;

  constructor(private screen: Screen) {
    this.pos = new Vec2(screen.width / 2, screen.height / 2);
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
    this.tScale = fov * this.screen.windowScale();

    this.scale += (this.tScale - this.scale) * (1 - Math.exp(-ZOOM_RATE * dt));
  }

  public getBounds(): {left: number; right: number; top: number; bottom: number} {
    const halfWidth = this.screen.width / 2 / this.scale;
    const halfHeight = this.screen.height / 2 / this.scale;

    return {
      left: this.pos.x - halfWidth,
      right: this.pos.x + halfWidth,
      top: this.pos.y - halfHeight,
      bottom: this.pos.y + halfHeight,
    };
  }

  public worldToScreen(worldPos: Vec2): Vec2 {
    return {
      x: (worldPos.x - this.pos.x) * this.scale + this.screen.width * 0.5,
      y: (worldPos.y - this.pos.y) * this.scale + this.screen.height * 0.5,
    };
  }

  public screenToWorld(screenX: number, screenY: number): Vec2 {
    return {
      x: (screenX - this.screen.width / 2) / this.scale + this.pos.x,
      y: (screenY - this.screen.height / 2) / this.scale + this.pos.y,
    };
  }
}
