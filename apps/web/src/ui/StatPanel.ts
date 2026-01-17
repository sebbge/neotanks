import type {Canvas} from '@/world/render';
import {Tank} from '@/world/entity';
import {STAT_NAMES} from '@/types';

export class StatPanel {
  public render(canvas: Canvas, tank: Tank): void {
    const ctx = canvas.getCtx();
    const panelX = 10;
    const panelY = 200;
    const lineHeight = 22;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
    ctx.fillRect(panelX, panelY, 200, lineHeight * 10);

    canvas.drawText(
      ctx,
      `Stat Points: ${tank.statPoints}`,
      panelX + 10,
      panelY + 20,
      14,
      1,
      {
        textAlign: 'left',
        fontWeight: 'bold',
      },
      '#FFD700',
      '#000'
    );

    for (let i = 0; i < STAT_NAMES.length; i++) {
      // TODO: show current stat points
      canvas.drawText(ctx, `[${i + 1}] ${STAT_NAMES[i]}`, panelX + 10, panelY + 45 + i * lineHeight, 12, 1, {
        textAlign: 'left',
        fontWeight: 'normal',
      });
    }
  }
}
