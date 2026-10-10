import type {Protocol} from '@/controller/Protocol';
import type {Inputs} from '@/player';
import type {Canvas} from '@/world/render';

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;
const LABEL_FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'normal'} as const;

const SHADE = 'rgba(10, 10, 20, 0.55)';
const SHADE_CLEAR = 'rgba(10, 10, 20, 0)';

const BUTTON_W = 220;
const BUTTON_H = 56;
const BUTTON_RADIUS = 14;
const BUTTON_OFFSET_Y = 110;
const BUTTON_COLOR = '#7ADB6E';

const STAT_GAP = 210;
const FADE_SPEED = 2.5;
const HOVER_SPEED = 14;

export class DeathScreen {
  private shown: Protocol.Packet.Input.Death | null = null;
  private fade = 0;
  private hover = 0;
  private armed = false;

  constructor(
    private inputs: Inputs,
    private onRespawn: () => void
  ) {}

  public render(canvas: Canvas, death: Protocol.Packet.Input.Death, dt: number): void {
    if (death !== this.shown) {
      this.shown = death;
      this.fade = 0;
      this.hover = 0;
      this.armed = false;
    }
    this.fade = Math.min(1, this.fade + FADE_SPEED * dt);

    const ctx = canvas.getCtx();
    const {width, height} = canvas.getDimensions();
    const centerX = width / 2;

    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.globalAlpha = this.fade;

    this.shade(ctx, width, height);
    this.title(canvas, death, centerX, height * 0.17);
    this.button(canvas, centerX, height / 2 + BUTTON_OFFSET_Y, dt);
    this.stats(canvas, death, centerX, height - 110);

    ctx.restore();
  }

  private shade(ctx: CanvasRenderingContext2D, width: number, height: number) {
    const gradient = ctx.createLinearGradient(0, 0, 0, height);
    gradient.addColorStop(0, SHADE);
    gradient.addColorStop(0.32, SHADE_CLEAR);
    gradient.addColorStop(0.62, SHADE_CLEAR);
    gradient.addColorStop(1, SHADE);
    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, width, height);
  }

  private title(canvas: Canvas, death: Protocol.Packet.Input.Death, x: number, y: number) {
    const ctx = canvas.getCtx();
    canvas.drawText(ctx, 'You were destroyed!', x, y, 48, 7, FONT, '#F77D7D', '#333');
    const killer = death.killerName || 'an unnamed tank';
    canvas.drawText(ctx, `by ${killer}`, x, y + 52, 24, 5, FONT, '#FFFFFF', '#333');
  }

  private button(canvas: Canvas, x: number, y: number, dt: number) {
    const ctx = canvas.getCtx();
    const left = x - BUTTON_W / 2;
    const top = y - BUTTON_H / 2;
    const {x: mx, y: my} = this.inputs.mousePos;
    const over = mx >= left && mx <= left + BUTTON_W && my >= top && my <= top + BUTTON_H;

    canvas.getElement().style.cursor = over ? 'pointer' : 'default';
    if (!this.inputs.leftClick) this.armed = true;
    if (over && this.armed && this.inputs.leftClick) {
      this.inputs.leftClick = false;
      this.onRespawn();
    }

    this.hover += ((over ? 1 : 0) - this.hover) * Math.min(1, HOVER_SPEED * dt);
    const scale = 1 + this.hover * 0.05;

    ctx.save();
    ctx.translate(x, y);
    ctx.scale(scale, scale);

    canvas.roundRect(ctx, -BUTTON_W / 2, -BUTTON_H / 2, BUTTON_W, BUTTON_H, BUTTON_RADIUS);
    ctx.fillStyle = canvas.blendTo(BUTTON_COLOR, '#ffffff', this.hover * 0.2);
    ctx.fill();
    ctx.lineWidth = 4;
    ctx.strokeStyle = canvas.darkenColor(BUTTON_COLOR, 0.6);
    ctx.stroke();

    canvas.drawText(ctx, 'Respawn', 0, 1, 26, 5, FONT, '#FFFFFF', canvas.darkenColor(BUTTON_COLOR, 0.45));
    ctx.restore();

    canvas.drawText(ctx, 'or press ENTER', x, y + BUTTON_H / 2 + 24, 14, 3, LABEL_FONT, '#EEEEEE', '#333');
  }

  private stats(canvas: Canvas, death: Protocol.Packet.Input.Death, x: number, y: number) {
    const ctx = canvas.getCtx();
    const entries: [string, string, string][] = [
      ['Score', death.score.toLocaleString(), '#FFFFFF'],
      ['Level', `${death.level}`, '#FFD780'],
      ['Tanks destroyed', `${death.kills}`, '#A8D4F7'],
    ];
    entries.forEach(([label, value, color], i) => {
      const cx = x + (i - 1) * STAT_GAP;
      canvas.drawText(ctx, label, cx, y, 15, 3, LABEL_FONT, '#DDDDDD', '#333');
      canvas.drawText(ctx, value, cx, y + 32, 30, 5, FONT, color, '#333');
    });
  }
}
