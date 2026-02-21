import type {Canvas} from '@/world/render';
import type {Rect} from '@/types';
import type {Tank} from '@/world/entity';

export class Minimap {
  private readonly size = 175;
  private readonly margin = 12;
  private readonly padding = 2;

  public render(canvas: Canvas, tank: Tank, bounds: Rect): void {
    const ctx = canvas.getCtx();
    const dim = canvas.getDimensions();

    const outerX = dim.width - this.size - this.margin;
    const outerY = dim.height - this.size - this.margin;

    ctx.save();
    ctx.fillStyle = 'rgba(205, 205, 205, 0.8)';
    ctx.strokeStyle = 'rgba(0, 0, 0, 0.3)';
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.rect(outerX, outerY, this.size, this.size);
    ctx.fill();
    ctx.stroke();

    const mapX = outerX + this.padding;
    const mapY = outerY + this.padding;
    const mapSize = this.size - this.padding * 2;

    const worldW = bounds.max.x - bounds.min.x;
    const worldH = bounds.max.y - bounds.min.y;
    const toMapX = (wx: number) => mapX + ((wx - bounds.min.x) / worldW) * mapSize;
    const toMapY = (wy: number) => mapY + ((wy - bounds.min.y) / worldH) * mapSize;

    const px = toMapX(tank.pos.x);
    const py = toMapY(tank.pos.y);
    const arrowSize = 6;

    ctx.save();
    ctx.translate(px, py);
    ctx.rotate(tank.angle);

    ctx.beginPath();
    ctx.moveTo(arrowSize, 0);
    ctx.lineTo(-arrowSize * 0.6, -arrowSize * 0.5);
    ctx.lineTo(-arrowSize * 0.6, arrowSize * 0.5);
    ctx.closePath();

    ctx.fillStyle = tank.color;
    ctx.fill();
    ctx.strokeStyle = canvas.darkenColor(tank.color);
    ctx.lineWidth = 1.5;
    ctx.stroke();
    ctx.restore();

    ctx.restore();
  }
}
