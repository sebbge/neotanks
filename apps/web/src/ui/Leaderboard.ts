import type {Canvas} from '@/world/render';
import {Tank} from '@/world/entity';

export class Leaderboard {
  public render(canvas: Canvas, tanks: Tank[], localPlayerId: number): void {
    const ctx = canvas.getCtx();
    const sortedTanks = [...tanks].sort((a, b) => b.level * 1000 + b.xp - (a.level * 1000 + a.xp)).slice(0, 10);

    const x = canvas.getDimensions().width - 180;
    const y = 20;

    // bg
    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.fillRect(x - 10, y - 10, 180, 30 + sortedTanks.length * 22);

    canvas.drawText(ctx, 'Leaderboard', x, y + 8, 14, 1, {textAlign: 'left', fontWeight: 'bold'});

    sortedTanks.forEach((tank, i) => {
      const isLocal = tank.id === localPlayerId;
      const color = isLocal ? '#FFD700' : '#fff';
      canvas.drawText(
        ctx,
        `${i + 1}. Lv.${tank.level}`,
        x,
        y + 30 + i * 22,
        12,
        1,
        {
          textAlign: 'left',
          fontWeight: 'normal',
        },
        color
      );
    });
  }
}
