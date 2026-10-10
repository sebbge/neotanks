import type {Canvas, NetStats} from '@/world/render';

const GREEN = '#85E37D';
const ORANGE = '#FFB347';
const RED = '#F77D7D';

function colorHigh(v: number, green: number, orange: number): string {
  if (v >= green) return GREEN;
  if (v >= orange) return ORANGE;
  return RED;
}

function colorLow(v: number, green: number, red: number): string {
  if (v <= green) return GREEN;
  if (v < red) return ORANGE;
  return RED;
}

export class GameStats {
  public render(
    canvas: Canvas,
    net: NetStats,
    counts: {tanks: number; bullets: number; shapes: number},
    fps: number,
    players: number
  ): void {
    const ctx = canvas.getCtx();
    const {latency, avgPacketSize, bytesPerSec, tps} = net;

    const panelW = 180;
    const panelH = 252;
    const radius = 10;

    ctx.lineWidth = 2;
    canvas.roundRect(ctx, 0, 0, panelW, panelH, radius);

    const fontSize = 16;
    const outline = 1.5;
    const dotX = 12;
    const textX = 24;
    let y = 18;
    const opts = {textAlign: 'left' as const, fontWeight: 'normal' as const, fontFamily: 'Fredoka, monospace'};

    const dot = (dy: number, color: string) => {
      ctx.save();
      ctx.beginPath();
      ctx.arc(dotX, dy, 4, 0, Math.PI * 2);
      ctx.fillStyle = color;
      ctx.fill();
      ctx.strokeStyle = canvas.darkenColor(color);
      ctx.lineWidth = 1.5;
      ctx.stroke();
      ctx.restore();
    };

    canvas.drawText(ctx, 'Region: Brazil', textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
    y += 18;
    canvas.drawText(ctx, `Players: ${players}`, textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
    y += 24;

    canvas.drawText(ctx, 'I/O', textX, y, fontSize + 1, outline, {...opts, fontWeight: 'bold'}, '#555', '#eee');
    y += 18;
    dot(y, colorHigh(fps, 50, 30));
    canvas.drawText(ctx, `Client FPS: ${fps.toFixed(0)}`, textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
    y += 16;
    dot(y, colorHigh(tps, 20, 14));
    canvas.drawText(ctx, `Server TPS: ${tps}`, textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
    y += 16;
    dot(y, colorLow(latency, 60, 120));
    canvas.drawText(ctx, `Avg. Ping: ${latency.toFixed(0)}ms`, textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
    y += 16;
    dot(y, colorLow(avgPacketSize, 150, 400));
    canvas.drawText(
      ctx,
      `Avg. Packet: ~${avgPacketSize.toFixed(0)}B`,
      textX,
      y,
      fontSize,
      outline,
      opts,
      '#777',
      '#f0f0eb'
    );
    y += 16;
    dot(y, colorLow(bytesPerSec, 4096, 12288));
    canvas.drawText(
      ctx,
      `Bandwidth: ${(bytesPerSec / 1024).toFixed(1)} KB/s`,
      textX,
      y,
      fontSize,
      outline,
      opts,
      '#777',
      '#f0f0eb'
    );
    y += 24;

    canvas.drawText(ctx, 'FOV', textX, y, fontSize + 1, outline, {...opts, fontWeight: 'bold'}, '#555', '#eee');
    y += 18;
    canvas.drawText(
      ctx,
      `Scale: ${canvas.camera.getScale().toFixed(2)}`,
      textX,
      y,
      fontSize,
      outline,
      opts,
      '#777',
      '#f0f0eb'
    );
    y += 16;
    canvas.drawText(ctx, `Tanks: ${counts.tanks}`, textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
    y += 16;
    canvas.drawText(ctx, `Shapes: ${counts.shapes}`, textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
    y += 16;
    canvas.drawText(ctx, `Bullets: ${counts.bullets}`, textX, y, fontSize, outline, opts, '#777', '#f0f0eb');
  }
}
