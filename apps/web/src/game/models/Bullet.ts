import type {Vec2} from '@/types';

export interface BulletState {
  id: number;
  ownerId: number;
  pos: Vec2;
  angle: number;
  radius: number;
  color: string;
  sides: number;
}

export interface Bullet extends BulletState {
  targetPos: Vec2;
}
