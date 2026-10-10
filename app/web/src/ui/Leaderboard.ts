import type {Canvas} from '@/world/render';
import {Tank} from '@/world/entity';

export class Leaderboard {
  public render(canvas: Canvas, tanks: Tank[], localPlayerId: number): void {
    const ctx = canvas.getCtx();
    const sortedTanks = [...tanks].sort((a, b) => b.level * 1000 + b.xp - (a.level * 1000 + a.xp)).slice(0, 10);

    const dim = canvas.getDimensions();
    const panelW = 190;
    const headerH = 28;
    const entryH = 22;
    const panelH = headerH + sortedTanks.length * entryH + 12;
    const panelX = dim.width - panelW - 14;
    const panelY = 14;
    const radius = 10;

    // panel bg
    ctx.fillStyle = 'rgba(242, 240, 235, 0.85)';
    canvas.roundRect(ctx, panelX, panelY, panelW, panelH, radius);
    ctx.fill();
    ctx.strokeStyle = '#555';
    ctx.lineWidth = 2.5;
    canvas.roundRect(ctx, panelX, panelY, panelW, panelH, radius);
    ctx.stroke();

    canvas.drawText(
      ctx,
      'Leaderboard',
      panelX + panelW / 2,
      panelY + headerH / 2 + 2,
      13,
      2,
      {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'},
      '#555',
      '#eee'
    );

    sortedTanks.forEach((tank, i) => {
      const isLocal = tank.id === localPlayerId;
      const entryY = panelY + headerH + 4 + i * entryH;

      if (isLocal) {
        ctx.fillStyle = 'rgba(133, 227, 125, 0.18)';
        canvas.roundRect(ctx, panelX + 6, entryY - 4, panelW - 12, entryH - 2, 4);
        ctx.fill();
      }

      const color = isLocal ? '#5fad58' : '#666';
      const nameColor = isLocal ? '#3B3B3B' : '#777';

      canvas.drawText(
        ctx,
        `${i + 1}.`,
        panelX + 20,
        entryY + entryH / 2 - 4,
        11,
        1.5,
        {textAlign: 'left', fontWeight: 'bold', fontFamily: 'Fredoka, Arial'},
        color,
        '#eee'
      );

      const displayName = tank.name || `Tank`;
      canvas.drawText(
        ctx,
        `${displayName}`,
        panelX + 36,
        entryY + entryH / 2 - 4,
        11,
        1.5,
        {textAlign: 'left', fontWeight: 'normal', fontFamily: 'Fredoka, Arial'},
        nameColor,
        '#eee'
      );

      canvas.drawText(
        ctx,
        `Lv.${tank.level}`,
        panelX + panelW - 14,
        entryY + entryH / 2 - 4,
        10,
        1.5,
        {textAlign: 'right', fontWeight: 'bold', fontFamily: 'Fredoka, Arial'},
        '#FFD780',
        '#888'
      );
    });
  }
}
