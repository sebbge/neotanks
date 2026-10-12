import type {Canvas} from '@/world/render';
import type {Tank} from '@/world/entity';
import {Theme} from '@/theme';

const EDGE_INSET = 28;
const LENGTH = 22;
const WIDTH = 26;
const MAX_ALPHA = 0.22;
const FADE_SPEED = 5;
const TURN_SPEED = 10;
const OFFSCREEN_MARGIN = 20;

export class LeaderArrow {
  private alpha = 0;
  private angle: number | null = null;

  public render(canvas: Canvas, tank: Tank, dt: number): void {
    const {width, height} = canvas.getDimensions();
    const camera = canvas.camera;
    const origin = camera.worldToScreen(tank.pos);
    const leader = tank.leader ? camera.worldToScreen(tank.leader) : null;

    const offscreen =
      leader !== null &&
      (leader.x < -OFFSCREEN_MARGIN ||
        leader.y < -OFFSCREEN_MARGIN ||
        leader.x > width + OFFSCREEN_MARGIN ||
        leader.y > height + OFFSCREEN_MARGIN);
    const step = Math.min(1, FADE_SPEED * dt);
    this.alpha += ((offscreen ? 1 : 0) - this.alpha) * step;

    if (leader) {
      const target = Math.atan2(leader.y - origin.y, leader.x - origin.x);
      if (this.angle === null || this.alpha < 0.01) this.angle = target;
      else {
        const turn = Math.atan2(Math.sin(target - this.angle), Math.cos(target - this.angle));
        this.angle += turn * Math.min(1, TURN_SPEED * dt);
      }
    }
    if (this.angle === null || this.alpha < 0.01) return;

    // Cast a ray from the tank toward the leader and stop just inside the screen edge.
    const dx = Math.cos(this.angle);
    const dy = Math.sin(this.angle);
    const tx = dx > 0 ? (width - EDGE_INSET - origin.x) / dx : dx < 0 ? (EDGE_INSET - origin.x) / dx : Infinity;
    const ty = dy > 0 ? (height - EDGE_INSET - origin.y) / dy : dy < 0 ? (EDGE_INSET - origin.y) / dy : Infinity;
    const reach = Math.max(0, Math.min(tx, ty));

    const ctx = canvas.getCtx();
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.globalAlpha = this.alpha * MAX_ALPHA;
    ctx.translate(origin.x + dx * reach, origin.y + dy * reach);
    ctx.rotate(this.angle);
    ctx.beginPath();
    ctx.moveTo(LENGTH / 2, 0);
    ctx.lineTo(-LENGTH / 2, -WIDTH / 2);
    ctx.lineTo(-LENGTH / 4, 0);
    ctx.lineTo(-LENGTH / 2, WIDTH / 2);
    ctx.closePath();
    ctx.fillStyle = Theme.dark ? '#e6e6ec' : '#000000';
    ctx.fill();
    ctx.restore();
  }
}
