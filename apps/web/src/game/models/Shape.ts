import type {Vec2} from '@/types';

export const ShapeType = {
  Square: 0,
  Triangle: 1,
  Pentagon: 2,
  Hexagon: 3,
} as const;

export type ShapeType = (typeof ShapeType)[keyof typeof ShapeType];

export interface ShapeState {
  id: number;
  shapeType: ShapeType;
  pos: Vec2;
  angle: number;
  radius: number;
  color: string;
  health: number;
  maxHealth: number;
}

export interface Shape extends ShapeState {
  targetPos: Vec2;
  targetAngle: number;
}
