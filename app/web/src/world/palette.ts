import type {Protocol} from '@/controller/Protocol';
import {hexColor} from '@/controller/Protocol';

const OWN = '#5F79F2';
const ENEMY = '#F45B5D';
const TEAMS = ['#5F79F2', '#F45B5D', '#63D471', '#A56CF2'];
const NEUTRAL = '#C0C0C0';
export const TEAM_NAMES = ['blue', 'red', 'green', 'purple'];

export const HEALTH_HIGH = '#85E37D';
export const HEALTH_MID = '#FFB347';
export const HEALTH_LOW = '#F77D7D';
export const REGEN = '#F7A8B8';

export const HEALTH_LOW_BELOW = 0.3;

export function healthColor(fraction: number): string {
  if (fraction >= 0.6) return HEALTH_HIGH;
  if (fraction >= HEALTH_LOW_BELOW) return HEALTH_MID;
  return HEALTH_LOW;
}

export function paintColor(paint: Protocol.Paint): string {
  switch (paint.kind) {
    case 'own':
      return OWN;
    case 'auto':
      return ENEMY;
    case 'team':
      return TEAMS[paint.team % TEAMS.length]!;
    case 'rgb':
      return hexColor(paint.rgb);
  }
}

export function teamColor(team: number | null): string {
  return team === null ? NEUTRAL : TEAMS[team % TEAMS.length]!;
}
