export const STAT_NAMES = [
  'Health Regen',
  'Max Health',
  'Body Damage',
  'Bullet Speed',
  'Bullet Penetration',
  'Bullet Damage',
  'Reload',
  'Tank Speed',
] as const;

export class Vec2 {
  x: number = 0;
  y: number = 0;

  constructor(x: number, y: number) {
    this.x = x;
    this.y = y;
  }

  static zero() {
    return new Vec2(0, 0);
  }
}
export class Rect {
  min: Vec2;
  max: Vec2;

  constructor(min: Vec2, max: Vec2) {
    this.min = min;
    this.max = max;
  }

  center(): Vec2 {
    return new Vec2((this.min.x + this.max.x) / 2, (this.min.y + this.max.y) / 2);
  }

  clampCircle(pos: Vec2, radius: number): Vec2 {
    return new Vec2(
      Math.max(this.min.x + radius, Math.min(this.max.x - radius, pos.x)),
      Math.max(this.min.y + radius, Math.min(this.max.y - radius, pos.y))
    );
  }
}

export type MapN<T> = Map<number, T>;
