import type {Vec2} from '@/types';

export interface Death {
  victimId: number;
  victimName: string;
  killerId: number;
  killerName: string;
  level: number;
  score: number;
  kills: number;
}

export interface DeathEffect {
  pos: Vec2;
  radius: number;
  color: string;
  type: 'tank' | 'bullet' | 'shape';
  shapeType?: number;
  angle: number;
  alpha: number;
  scale: number;
  lifetime: number;
  maxLifetime: number;
}
