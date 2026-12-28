export const STAR_INNER = 0.6;

export function outline(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
  sides: number,
  angle: number,
  star: boolean
) {
  const points = star ? sides * 2 : sides;
  const inner = radius * Math.cos(Math.PI / sides) * STAR_INNER;
  for (let i = 0; i < points; i++) {
    const a = angle + (i * Math.PI * 2) / points;
    const r = star && i % 2 === 1 ? inner : radius;
    if (i === 0) ctx.moveTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
    else ctx.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
  }
  ctx.closePath();
}

export function shapeOutline(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
  sides: number,
  angle: number
) {
  const offset = sides === 4 ? Math.PI / 4 : -Math.PI / 2;
  outline(ctx, x, y, radius * Math.SQRT2, sides, angle + offset, false);
}
