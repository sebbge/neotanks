// message types (must match server proto.rs)
export const MessageType = {
  // client -> server
  Join: 0x01,
  Input: 0x02,
  Ping: 0x03,
  Upgrade: 0x04,

  // server -> client
  Welcome: 0x10,
  WorldState: 0x11,
  PlayerJoined: 0x12,
  PlayerLeft: 0x13,
  Pong: 0x14,
  Death: 0x15,
  Error: 0xff,
} as const;

export interface TankState {
  id: number;
  x: number;
  y: number;
  angle: number;
  radius: number;
  health: number;
  maxHealth: number;
  level: number;
  xp: number;
  statPoints: number;
  color: string;
  name: string;
}

export interface BulletState {
  id: number;
  ownerId: number;
  x: number;
  y: number;
  radius: number;
  color: string;
}

export const ShapeType = {
  Square: 0,
  Triangle: 1,
  Pentagon: 2,
} as const;

export type ShapeType = (typeof ShapeType)[keyof typeof ShapeType];

export interface ShapeState {
  id: number;
  shapeType: ShapeType;
  x: number;
  y: number;
  angle: number;
  radius: number;
  health: number;
  maxHealth: number;
  color: string;
}

export interface GameState {
  tanks: Map<number, TankState>;
  bullets: Map<number, BulletState>;
  shapes: Map<number, ShapeState>;
  playerId: number | null;
}

export interface InputState {
  moveX: number;
  moveY: number;
  targetAngle: number;
  shooting: boolean;
}

// TODO: to server
export const STAT_NAMES = [
  'Health Regen',
  'Max Health',
  'Body Damage',
  'Bullet Speed',
  'Bullet Penetration',
  'Bullet Damage',
  'Reload',
  'Movement Speed',
] as const;
