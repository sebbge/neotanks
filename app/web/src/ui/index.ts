import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';
import type {Controller} from '@/controller';
import type {Inputs} from '@/player';
import type {Tank} from '@/world/entity';
import {EvolutionUI} from './Evolutions';

export class UI {
  private uiOverlay: HTMLElement;
  private nameInput: HTMLInputElement;
  private playBtn: HTMLButtonElement;
  private statusEl: HTMLElement;

  private evolutionUI: EvolutionUI;

  constructor(
    private controller: Controller,
    inputs: Inputs,
    private onJoin: (name: string) => void
  ) {
    this.uiOverlay = document.getElementById('ui-overlay')!;
    this.nameInput = document.getElementById('name-input') as HTMLInputElement;
    this.playBtn = document.getElementById('play-btn') as HTMLButtonElement;
    this.statusEl = document.getElementById('status')!;

    this.evolutionUI = new EvolutionUI(controller, inputs);

    this.playBtn.addEventListener('click', () => this.handleJoin());
    this.nameInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') this.handleJoin();
    });
  }

  private handleJoin() {
    this.onJoin(this.getName());
  }

  public getName(): string {
    let name = this.nameInput.value.trim();
    if (!name) name = 'Tank' + Math.floor(Math.random() * 1000);
    return name;
  }

  public updateStatus(connected: boolean) {
    if (!connected) {
      this.statusEl.textContent = 'Connecting...';
      this.statusEl.className = '';
    } else {
      this.statusEl.textContent = 'Connected';
      this.statusEl.className = 'connected';
    }
  }

  public setVisible(visible: boolean) {
    if (visible) {
      this.uiOverlay.classList.remove('hidden');
    } else {
      this.uiOverlay.classList.add('hidden');
    }
  }

  public renderEvolution(canvas: Canvas, tank: Tank, defs: Protocol.Defs, dt: number) {
    this.evolutionUI.render(canvas, tank, defs, dt);
  }
}

export {XPBar} from './XPBar';
export {StatPanel} from './StatPanel';
export {Leaderboard} from './Leaderboard';
export {DeathScreen} from './DeathScreen';
export {GameStats} from './GameStats';
export {Minimap} from './Minimap';
