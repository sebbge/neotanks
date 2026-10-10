import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';

export class DeathScreen {
  public render(canvas: Canvas, death: Protocol.Packet.Input.Death): void {
    const ctx = canvas.getCtx();
    const canvasD = canvas.getDimensions();
    const centerX = canvasD.width / 2;
    const centerY = canvasD.height / 2;

    // dim overlay
    ctx.fillStyle = 'rgba(20, 20, 30, 0.5)';
    ctx.fillRect(0, 0, canvasD.width, canvasD.height);

    const panelWidth = 420;
    const panelHeight = 280;
    const panelX = centerX - panelWidth / 2;
    const panelY = centerY - panelHeight / 2;
    const radius = 14;

    // panel bg
    ctx.fillStyle = '#F2F0EB';
    canvas.roundRect(ctx, panelX, panelY, panelWidth, panelHeight, radius);
    ctx.fill();

    // panel shadow
    ctx.shadowColor = 'rgba(0,0,0,0.2)';
    ctx.shadowBlur = 24;
    ctx.shadowOffsetY = 6;
    canvas.roundRect(ctx, panelX, panelY, panelWidth, panelHeight, radius);
    ctx.fill();
    ctx.shadowColor = 'transparent';
    ctx.shadowBlur = 0;
    ctx.shadowOffsetY = 0;

    // panel border
    ctx.strokeStyle = '#555';
    ctx.lineWidth = 3;
    canvas.roundRect(ctx, panelX, panelY, panelWidth, panelHeight, radius);
    ctx.stroke();

    // title
    canvas.drawText(
      ctx,
      'You were destroyed',
      centerX,
      panelY + 48,
      26,
      3,
      {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'},
      '#F77D7D',
      '#444'
    );

    // divider
    ctx.strokeStyle = '#ddd';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(panelX + 40, panelY + 72);
    ctx.lineTo(panelX + panelWidth - 40, panelY + 72);
    ctx.stroke();

    // killed by
    canvas.drawText(
      ctx,
      'by',
      centerX,
      panelY + 96,
      13,
      1.5,
      {fontFamily: 'Fredoka, Arial', fontWeight: 'normal'},
      '#aaa',
      '#f5f5f0'
    );
    canvas.drawText(
      ctx,
      death.killerName,
      centerX,
      panelY + 120,
      20,
      2.5,
      {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'},
      '#555',
      '#eee'
    );

    // stats
    const statsY = panelY + 158;
    const statGap = 30;

    canvas.drawText(
      ctx,
      'Final Score',
      centerX - 8,
      statsY,
      12,
      1.5,
      {textAlign: 'right', fontFamily: 'Fredoka, Arial', fontWeight: 'normal'},
      '#999',
      '#f5f5f0'
    );
    canvas.drawText(
      ctx,
      death.score.toLocaleString(),
      centerX + 8,
      statsY,
      13,
      1.5,
      {textAlign: 'left', fontFamily: 'Fredoka, Arial', fontWeight: 'bold'},
      '#555',
      '#eee'
    );

    canvas.drawText(
      ctx,
      'Level Achieved',
      centerX - 8,
      statsY + statGap,
      12,
      1.5,
      {textAlign: 'right', fontFamily: 'Fredoka, Arial', fontWeight: 'normal'},
      '#999',
      '#f5f5f0'
    );
    canvas.drawText(
      ctx,
      `${death.level}`,
      centerX + 8,
      statsY + statGap,
      13,
      1.5,
      {textAlign: 'left', fontFamily: 'Fredoka, Arial', fontWeight: 'bold'},
      '#FFD780',
      '#888'
    );

    canvas.drawText(
      ctx,
      'Tanks Destroyed',
      centerX - 8,
      statsY + statGap * 2,
      12,
      1.5,
      {textAlign: 'right', fontFamily: 'Fredoka, Arial', fontWeight: 'normal'},
      '#999',
      '#f5f5f0'
    );
    canvas.drawText(
      ctx,
      `${death.kills}`,
      centerX + 8,
      statsY + statGap * 2,
      13,
      1.5,
      {textAlign: 'left', fontFamily: 'Fredoka, Arial', fontWeight: 'bold'},
      '#A8D4F7',
      '#668'
    );

    canvas.drawText(
      ctx,
      'Press ENTER to respawn',
      centerX,
      panelY + panelHeight - 24,
      12,
      1.5,
      {fontFamily: 'Fredoka, Arial', fontWeight: 'normal'},
      '#bbb',
      '#f5f5f0'
    );
  }
}
