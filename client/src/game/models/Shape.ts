import type {Vec2} from '@/types';

export const ShapeType = {
  Square: 0,
  Triangle: 1,
  Pentagon: 2,
} as const;

export type ShapeType = (typeof ShapeType)[keyof typeof ShapeType];

export interface ShapeState {
  id: number;
  shapeType: ShapeType;
  pos: Vec2;
  angle: number;
  radius: number;
  health: number;
  maxHealth: number;
  color: string;
}

export interface Shape extends ShapeState {}
