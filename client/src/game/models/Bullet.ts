import type {Vec2} from '@/types';

export interface BulletState {
  id: number;
  ownerId: number;
  pos: Vec2;
  radius: number;
  color: string;
}

export interface Bullet extends BulletState {
  targetPos: Vec2;
}
