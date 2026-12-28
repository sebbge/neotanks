import type {Canvas} from '@/world/render';

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;
const DURATION = 2.5;
const FADE = 0.4;
const FADE_IN = 0.2;
const MAX_LINES = 5;
const TOP = 90;
const TOUCH_TOP = 150;
const SPACING = 30;

interface Line {
  text: string;
  color: string;
  duration: number;
  age: number;
}

export class Notice {
  private lines: Line[] = [];

  public show(text: string, color = '#FFFFFF', duration = DURATION) {
    this.lines = this.lines.filter((l) => l.text !== text);
    this.lines.unshift({text, color, duration, age: 0});
    this.lines.length = Math.min(this.lines.length, MAX_LINES);
  }

  public clear() {
    this.lines = [];
  }

  public render(canvas: Canvas, dt: number) {
    for (const line of this.lines) line.age += dt;
    this.lines = this.lines.filter((l) => l.duration < 0 || l.age < l.duration);
    if (this.lines.length === 0) return;

    const ctx = canvas.getCtx();
    const {width, touch} = canvas.hud;
    const top = touch ? TOUCH_TOP : TOP;

    ctx.save();
    canvas.hud.begin();
    this.lines.forEach((line, i) => {
      const fadeOut = line.duration < 0 ? 1 : (line.duration - line.age) / FADE;
      ctx.globalAlpha = Math.max(0, Math.min(1, fadeOut, line.age / FADE_IN));
      canvas.drawText(ctx, line.text, width / 2, top + i * SPACING, 22, 5, FONT, line.color, '#333');
    });
    ctx.restore();
  }
}
