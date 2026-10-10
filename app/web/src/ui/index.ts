import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';
import type {Controller} from '@/controller';
import type {Inputs} from '@/player';
import type {Tank} from '@/world/entity';
import {EvolutionUI} from './Evolutions';
import {StatPanel} from './StatPanel';
import {CustomSelect} from './CustomSelect';

interface Lobby {
  id: string;
  name: string;
}

interface Region {
  url: string;
  lobbies: Lobby[];
}

type MasterData = Record<string, Region>;

export class UI {
  private uiOverlay: HTMLElement;
  private nameInput: HTMLInputElement;
  private playBtn: HTMLButtonElement;
  private regionSelect: HTMLSelectElement;
  private lobbySelect: HTMLSelectElement;

  private evolutionUI: EvolutionUI;
  private statPanel: StatPanel;
  private regionCS: CustomSelect;
  private lobbyCS: CustomSelect;
  private master: MasterData = {};

  constructor(
    private controller: Controller,
    inputs: Inputs,
    private onJoin: (name: string) => void
  ) {
    this.uiOverlay = document.getElementById('ui-overlay')!;
    this.nameInput = document.getElementById('name-input') as HTMLInputElement;
    this.playBtn = document.getElementById('play-btn') as HTMLButtonElement;
    this.regionSelect = document.getElementById('region-select') as HTMLSelectElement;
    this.lobbySelect = document.getElementById('lobby-select') as HTMLSelectElement;

    this.evolutionUI = new EvolutionUI(controller, inputs);
    this.statPanel = new StatPanel(controller, inputs);

    this.regionCS = new CustomSelect(this.regionSelect);
    this.lobbyCS = new CustomSelect(this.lobbySelect);

    this.playBtn.addEventListener('click', () => this.handleJoin());
    this.nameInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') this.handleJoin();
    });
    this.regionSelect.addEventListener('change', () => {
      this.populateLobbies();
      this.savePreferences();
    });
    this.lobbySelect.addEventListener('change', () => {
      this.savePreferences();
      if (this.controller.isConnected()) this.controller.switchLobby(this.getLobbyId());
    });

    this.updateStatus(false);
    this.fetchMaster();
  }

  private async fetchMaster() {
    try {
      const res = await fetch('/meta/master');
      this.master = (await res.json()) as MasterData;
      this.populateRegions();
      this.autoConnect();
    } catch (e) {
      console.warn('Failed to fetch master data', e);
    }
  }

  private populateRegions() {
    this.regionSelect.innerHTML = '';
    const keys = Object.keys(this.master);
    const saved = localStorage.getItem('preferred-region');

    for (const key of keys) {
      const opt = document.createElement('option');
      opt.value = key;
      opt.textContent = key.charAt(0).toUpperCase() + key.slice(1);
      this.regionSelect.appendChild(opt);
    }

    if (saved && keys.includes(saved)) this.regionSelect.value = saved;

    this.regionCS.refresh();
    this.populateLobbies();
  }

  private populateLobbies() {
    this.lobbySelect.innerHTML = '';
    const region = this.master[this.regionSelect.value];
    if (!region) return;

    const saved = localStorage.getItem('preferred-lobby');

    for (const lobby of region.lobbies) {
      const opt = document.createElement('option');
      opt.value = lobby.id;
      opt.textContent = lobby.name;
      this.lobbySelect.appendChild(opt);
    }

    if (saved && region.lobbies.some((l) => l.id === saved)) {
      this.lobbySelect.value = saved;
    }

    this.lobbyCS.refresh();
  }

  private savePreferences() {
    localStorage.setItem('preferred-region', this.regionSelect.value);
    localStorage.setItem('preferred-lobby', this.lobbySelect.value);
  }

  private autoConnect() {
    const url = this.getRegionUrl();
    console.log(url);
    if (!url) return;
    this.controller.setUrl(url);
    this.controller
      .connect()
      .then(() => {
        this.controller.switchLobby(this.getLobbyId());
      })
      .catch(() => {
        console.warn('Auto-connect failed');
      });
  }

  public getRegionUrl(): string {
    const region = this.master[this.regionSelect.value];
    if (!region) return '';
    return region.url;
  }

  public getLobbyId(): string {
    return this.lobbySelect.value;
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
      this.playBtn.textContent = 'Connecting...';
      this.playBtn.classList.add('connecting');
    } else {
      this.playBtn.textContent = 'Play';
      this.playBtn.classList.remove('connecting');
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

  public renderStats(canvas: Canvas, tank: Tank, dt: number) {
    this.statPanel.render(canvas, tank, dt);
  }

  public capturesPointer(): boolean {
    return this.evolutionUI.capturesPointer() || this.statPanel.capturesPointer();
  }
}

export {XPBar} from './XPBar';
export {StatPanel} from './StatPanel';
export {Leaderboard} from './Leaderboard';
export {DeathScreen} from './DeathScreen';
export {GameStats} from './GameStats';
export {Minimap} from './Minimap';
