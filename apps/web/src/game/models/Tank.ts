import type {Vec2} from '@/types';

export interface TankState {
  id: number;
  pos: Vec2;
  angle: number;
  radius: number;
  fov: number;
  health: number;
  maxHealth: number;
  level: number;
  xp: number;
  statPoints: number;
  color: string;
  name: string;
  sides: number;
}

export interface Tank extends TankState {
  target: Vec2;
  targetAngle: number;

  // visuals 0-1
  barrelRecoil: number;
}
