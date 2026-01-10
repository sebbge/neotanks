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
}

export type MapN<T> = Map<number, T>;
