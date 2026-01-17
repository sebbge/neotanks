import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';

export class DeathScreen {
  public render(canvas: Canvas, death: Protocol.Packet.Input.Death): void {
    const ctx = canvas.getCtx();
    const canvasD = canvas.getDimensions();
    const centerX = canvasD.width / 2;
    const centerY = canvasD.height / 2;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.fillRect(0, 0, canvasD.width, canvasD.height);

    const panelWidth = 500;
    const panelHeight = 280;
    const panelX = centerX - panelWidth / 2;
    const panelY = centerY - panelHeight / 2;

    ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
    ctx.fillRect(panelX, panelY, panelWidth, panelHeight);

    ctx.fillStyle = '#c0c0c0';
    ctx.font = '32px Ubuntu, Arial, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('You were destroyed', centerX, panelY + 50);

    ctx.strokeStyle = '#555';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(panelX + 50, panelY + 80);
    ctx.lineTo(panelX + panelWidth - 50, panelY + 80);
    ctx.stroke();

    ctx.fillStyle = '#999';
    ctx.font = '16px Ubuntu, Arial, sans-serif';
    ctx.fillText('by', centerX, panelY + 105);
    ctx.fillStyle = '#fff';
    ctx.font = '22px Ubuntu, Arial, sans-serif';
    ctx.fillText(death.killerName, centerX, panelY + 130);

    const statsStartY = panelY + 170;
    const statHeight = 25;

    ctx.fillStyle = '#999';
    ctx.font = '14px Ubuntu, Arial, sans-serif';
    ctx.textAlign = 'right';
    ctx.fillText('Final Score:', centerX - 10, statsStartY);
    ctx.fillStyle = '#fff';
    ctx.textAlign = 'left';
    ctx.fillText(death.score.toLocaleString(), centerX + 10, statsStartY);

    ctx.fillStyle = '#999';
    ctx.textAlign = 'right';
    ctx.fillText('Level Achieved:', centerX - 10, statsStartY + statHeight);
    ctx.fillStyle = '#FFD34E';
    ctx.textAlign = 'left';
    ctx.fillText(`${death.level}`, centerX + 10, statsStartY + statHeight);

    ctx.fillStyle = '#999';
    ctx.textAlign = 'right';
    ctx.fillText('Tanks Destroyed:', centerX - 10, statsStartY + statHeight * 2);
    ctx.fillStyle = '#00B2E1';
    ctx.textAlign = 'left';
    ctx.fillText(`${death.kills}`, centerX + 10, statsStartY + statHeight * 2);

    ctx.fillStyle = '#888';
    ctx.font = '14px Ubuntu, Arial, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText('Press ENTER to respawn', centerX, panelY + panelHeight - 20);
  }
}
