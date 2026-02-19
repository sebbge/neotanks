import type {Canvas} from '@/world/render';
import type {Player} from '@/player';

export class GameStats {
  public render(
    canvas: Canvas,
    latency: number,
    counts: {tanks: number; bullets: number; shapes: number},
    avgPacketSize: number,
    tps: number,
    fps: number,
    player: Player
  ): void {
    const ctx = canvas.getCtx();

    ctx.textAlign = 'left';
    canvas.drawText(ctx, `FPS: ${fps.toFixed(0)}`, 10, 25, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });
    canvas.drawText(ctx, `Ping: ${latency.toFixed(0)}ms`, 10, 45, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });
    canvas.drawText(ctx, `TPS: ${tps}`, 10, 65, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });
    canvas.drawText(ctx, `In: ~${avgPacketSize.toFixed(0)}B`, 10, 85, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });

    canvas.drawText(ctx, `Tanks: ${counts.tanks}`, 10, 115, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });
    canvas.drawText(ctx, `Shapes: ${counts.shapes}`, 10, 135, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });
    canvas.drawText(ctx, `Bullets: ${counts.bullets}`, 10, 155, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });

    canvas.drawText(ctx, `Score: ${player.getTank()?.xp || 0}`, 10, 185, 14, 1, {
      textAlign: 'left',
      fontFamily: 'monospace',
    });
  }
}
