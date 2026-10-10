import type {Canvas} from '@/world/render';

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;
const DURATION = 2.5;
const FADE = 0.4;

export class Notice {
  private text = '';
  private age = DURATION;

  public show(text: string) {
    this.text = text;
    this.age = 0;
  }

  public render(canvas: Canvas, dt: number) {
    if (this.age >= DURATION) return;
    this.age += dt;

    const ctx = canvas.getCtx();
    const {width} = canvas.getDimensions();
    const alpha = Math.min(1, (DURATION - this.age) / FADE, this.age / 0.1);

    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.globalAlpha = Math.max(0, alpha);
    canvas.drawText(ctx, this.text, width / 2, 90, 22, 5, FONT, '#FFFFFF', '#333');
    ctx.restore();
  }
}
