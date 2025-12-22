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

export interface Vec2 {
  x: number;
  y: number;
}
export interface Rect {
  min: Vec2;
  max: Vec2;
}

export type MapN<T> = Map<number, T>;
