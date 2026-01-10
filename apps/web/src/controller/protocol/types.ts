import type {Vec2} from '@/types';

export interface RPoly {
  radius: number;
  sides: number;
}

export interface IPoly {
  radius: number;
  vertices: Vec2[];
}

export interface CannonDef {
  dist: Vec2;
  angleOffset: number;
  bbox: IPoly;
  retract: number;
  bulletBbox: RPoly;
}

export interface Evolution {
  mId: number;
  level: number;
}

export interface TankDef {
  mId: number;
  to: Evolution[];
  bbox: RPoly;
  cannons: CannonDef[];
}

export interface Defs {
  tanks: TankDef[];
}
