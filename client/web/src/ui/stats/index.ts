import type {Canvas} from '@/world/render';
import type {Controller} from '@/controller';
import type {Tank} from '@/world/entity';
import {STAT_NAMES} from '@/types';
import {Bars} from './Bars';
import {Panel} from './Panel';
import {Sheet} from './Sheet';

export interface Layout {
  render(canvas: Canvas, tank: Tank, ids: number[], dt: number): void;
}

export class Stats {
  private readonly bars: Bars;
  private readonly panel: Panel;
  private readonly sheet: Sheet;

  constructor(controller: Controller) {
    this.bars = new Bars(controller);
    this.panel = new Panel(this.bars);
    this.sheet = new Sheet(this.bars);
  }

  public static available(tank: Tank): number[] {
    return STAT_NAMES.map((_, id) => id).filter((id) => tank.stats[id] !== undefined);
  }

  public reset(): void {
    this.sheet.reset();
  }

  public render(canvas: Canvas, tank: Tank, dt: number): void {
    const ids = Stats.available(tank);
    if (ids.length === 0) return;

    this.bars.animate(tank, ids, dt);
    const layout: Layout = canvas.hud.touch ? this.sheet : this.panel;
    layout.render(canvas, tank, ids, dt);
  }
}
