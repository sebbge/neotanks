import type {Canvas} from '@/world/render';
import type {Inputs} from '@/player';
import {Stick} from '@/player/inputs/Sticks';
import {Theme} from '@/theme';

const FONT = {fontFamily: 'Fredoka, Arial', fontWeight: 'bold'} as const;

const REST_X = 150;
const REST_BOTTOM = 140;
const RING_RADIUS = 78;
const KNOB_RADIUS = 34;

const BUTTON_RADIUS = 33;
const BUTTON_X = 56;
const BUTTON_GAP = 80;
const BUTTON_BOTTOM = 268;
const BUTTON_TOP = 215;
const BUTTON_ON = '#7ADB6E';

export class TouchControls {
  constructor(
    private inputs: Inputs,
    private onAuto: () => void
  ) {}

  public render(canvas: Canvas, drones: boolean): void {
    const {hud} = canvas;
    if (!hud.touch) return;

    const {width, height} = hud;
    const {sticks} = this.inputs;
    const ctx = canvas.getCtx();

    ctx.save();
    hud.begin();
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';

    this.stick(ctx, sticks.left, REST_X, height - REST_BOTTOM, TouchControls.arrows);
    this.stick(ctx, sticks.right, width - REST_X, height - REST_BOTTOM, TouchControls.crosshair);

    const y = Math.max(BUTTON_TOP, height - BUTTON_BOTTOM);
    this.button(canvas, width - BUTTON_X, y, 'AUTO', this.inputs.auto, this.onAuto);
    if (drones) {
      this.button(canvas, width - BUTTON_X - BUTTON_GAP, y, 'REPEL', sticks.repel, () => {
        sticks.repel = !sticks.repel;
      });
    }
    ctx.restore();
  }

  private static ink(alpha: number): string {
    return `rgba(${Theme.palette.grid}, ${alpha})`;
  }

  private stick(
    ctx: CanvasRenderingContext2D,
    stick: Stick,
    restX: number,
    restY: number,
    icon: (ctx: CanvasRenderingContext2D) => void
  ) {
    const {held, tilt} = stick;
    const x = held ? stick.origin.x : restX;
    const y = held ? stick.origin.y : restY;

    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.arc(x, y, RING_RADIUS, 0, Math.PI * 2);
    ctx.fillStyle = TouchControls.ink(held ? 0.1 : 0.05);
    ctx.fill();
    ctx.strokeStyle = TouchControls.ink(held ? 0.35 : 0.16);
    ctx.stroke();

    ctx.save();
    ctx.translate(x + tilt.x * Stick.REACH, y + tilt.y * Stick.REACH);
    ctx.beginPath();
    ctx.arc(0, 0, KNOB_RADIUS, 0, Math.PI * 2);
    ctx.fillStyle = TouchControls.ink(held ? 0.35 : 0.14);
    ctx.fill();
    ctx.strokeStyle = TouchControls.ink(held ? 0.6 : 0.3);
    icon(ctx);
    ctx.restore();
  }

  private static arrows(ctx: CanvasRenderingContext2D) {
    for (let i = 0; i < 4; i++) {
      ctx.rotate(Math.PI / 2);
      ctx.beginPath();
      ctx.moveTo(-6, -13);
      ctx.lineTo(0, -20);
      ctx.lineTo(6, -13);
      ctx.stroke();
    }
  }

  private static crosshair(ctx: CanvasRenderingContext2D) {
    ctx.beginPath();
    ctx.arc(0, 0, 11, 0, Math.PI * 2);
    ctx.stroke();
    for (let i = 0; i < 4; i++) {
      ctx.rotate(Math.PI / 2);
      ctx.beginPath();
      ctx.moveTo(0, -7);
      ctx.lineTo(0, -18);
      ctx.stroke();
    }
  }

  private button(canvas: Canvas, x: number, y: number, label: string, on: boolean, press: () => void) {
    const ctx = canvas.getCtx();
    canvas.hud.spot(x - BUTTON_RADIUS, y - BUTTON_RADIUS, BUTTON_RADIUS * 2, BUTTON_RADIUS * 2, press);

    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.arc(x, y, BUTTON_RADIUS, 0, Math.PI * 2);
    ctx.fillStyle = on ? BUTTON_ON : TouchControls.ink(0.12);
    ctx.fill();
    ctx.strokeStyle = on ? canvas.darkenColor(BUTTON_ON, 0.6) : TouchControls.ink(0.3);
    ctx.stroke();
    canvas.drawText(ctx, label, x, y + 1, 15, 3, FONT, '#fff', '#222');
  }
}
