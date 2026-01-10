import type {Vec2, Rect} from '@/types';

import type {Tank, Bullet, Shape} from '@/game/world/entity';
import type {TankDef} from '..';

export interface WorldState {
  tanks: Tank[];
  bullets: Bullet[];
  shapes: Shape[];
}
export interface Init {
  playerId: number;
  worldBounds: Rect;
  defs: {tanks: TankDef[]};
  world: WorldState;
}
type UpdatedEntity<T> = {id: number; mask: number; fields: (Partial<T> | T) & {pos?: Vec2; angle?: number}};
export interface Delta {
  tanksUpdated: Array<UpdatedEntity<Tank>>;
  tanksRemoved: number[];
  bulletsUpdated: Array<UpdatedEntity<Bullet>>;
  bulletsRemoved: number[];
  shapesUpdated: Array<UpdatedEntity<Shape>>;
  shapesRemoved: number[];
}
export interface PlayerLeft {
  id: number;
}
export interface PlayerJoined {
  id: number;
  name: string;
  x: number;
  y: number;
}
export interface Death {
  victimId: number;
  victimName: string;
  killerId: number;
  killerName: string;
  level: number;
  score: number;
  kills: number;
}
export interface Error {
  message: string;
}
export type Payload = Init | Delta | PlayerLeft | PlayerJoined | Death | Error | null;
export type Decoded = {
  type: number;
  payload: Payload;
};
