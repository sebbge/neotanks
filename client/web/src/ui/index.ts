import type {Protocol} from '@/controller/Protocol';
import type {Canvas} from '@/world/render';
import type {Controller} from '@/controller';
import type {Inputs} from '@/player';
import type {Tank} from '@/world/entity';
import {EvolutionUI} from './Evolutions';
import {DeathScreen} from './DeathScreen';
import {Stats} from './stats';
import {CustomSelect} from './CustomSelect';
import {Notice} from './Notice';
import {TouchControls} from './TouchControls';
import {Theme} from '@/theme';

interface Lobby {
  id: string;
  name: string;
}

interface Region {
  name: string;
  icon?: string;
  url: string;
  lobbies: Lobby[];
}

type MasterData = Record<string, Region>;

interface JoinInfo {
  name: string;
  region: string;
  lobby: string;
}

const LAST_JOIN_KEY = 'lastJoinInfo';

export class UI {
  private uiOverlay: HTMLElement;
  private nameInput: HTMLInputElement;
  private playBtn: HTMLButtonElement;
  private regionSelect: HTMLSelectElement;
  private lobbySelect: HTMLSelectElement;

  private evolutionUI: EvolutionUI;
  private stats: Stats;
  private deathScreen: DeathScreen;
  private touchControls: TouchControls;
  private notice = new Notice();
  private regionCS: CustomSelect;
  private lobbyCS: CustomSelect;
  private master: MasterData = {};
  private lastJoin: Partial<JoinInfo> = UI.loadLastJoin();

  constructor(
    private controller: Controller,
    private inputs: Inputs,
    private onJoin: (name: string) => void,
    onRespawn: () => void
  ) {
    this.uiOverlay = document.getElementById('ui-overlay')!;
    this.nameInput = document.getElementById('name-input') as HTMLInputElement;
    this.playBtn = document.getElementById('play-btn') as HTMLButtonElement;
    this.regionSelect = document.getElementById('region-select') as HTMLSelectElement;
    this.lobbySelect = document.getElementById('lobby-select') as HTMLSelectElement;
    this.nameInput.value = this.lastJoin.name ?? '';

    this.evolutionUI = new EvolutionUI(controller);
    this.stats = new Stats(controller);
    this.deathScreen = new DeathScreen(onRespawn);
    this.touchControls = new TouchControls(inputs, () => this.toggleAuto());

    this.regionCS = new CustomSelect(this.regionSelect);
    this.lobbyCS = new CustomSelect(this.lobbySelect);

    const themeToggle = document.getElementById('theme-toggle') as HTMLButtonElement;
    themeToggle.addEventListener('click', () => {
      Theme.toggle();
      themeToggle.blur();
    });

    this.playBtn.addEventListener('click', () => this.handleJoin());
    this.nameInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') this.handleJoin();
    });
    this.regionSelect.addEventListener('change', () => this.populateLobbies());
    this.lobbySelect.addEventListener('change', () => {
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
    const saved = this.lastJoin.region;

    for (const key of keys) {
      const region = this.master[key]!;
      const opt = document.createElement('option');
      opt.value = key;
      opt.textContent = region.name;
      if (region.icon) opt.dataset.icon = region.icon;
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

    const saved = this.lastJoin.lobby;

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

  private static loadLastJoin(): Partial<JoinInfo> {
    try {
      const raw = JSON.parse(localStorage.getItem(LAST_JOIN_KEY) ?? '{}');
      const str = (v: unknown) => (typeof v === 'string' ? v : undefined);
      return {name: str(raw?.name), region: str(raw?.region), lobby: str(raw?.lobby)};
    } catch {
      return {};
    }
  }

  private saveLastJoin() {
    this.lastJoin = {
      name: this.nameInput.value.trim(),
      region: this.regionSelect.value,
      lobby: this.lobbySelect.value,
    };
    localStorage.setItem(LAST_JOIN_KEY, JSON.stringify(this.lastJoin));
  }

  private autoConnect() {
    const url = this.getRegionUrl();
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

  public getRegionName(): string {
    const url = this.controller.getUrl();
    return Object.values(this.master).find((region) => region.url === url)?.name ?? '';
  }

  public getLobbyId(): string {
    return this.lobbySelect.value;
  }

  private handleJoin() {
    this.saveLastJoin();
    this.enterFullscreen();
    this.onJoin(this.getName());
  }

  private async enterFullscreen() {
    if (document.fullscreenElement) return;
    const touch = matchMedia('(pointer: coarse)').matches;
    const orientation = screen.orientation as ScreenOrientation & {lock?: (to: 'landscape') => Promise<void>};
    if (touch && !orientation?.lock) return;
    try {
      await document.documentElement.requestFullscreen();
      if (touch) await orientation.lock?.('landscape');
    } catch {}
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
    this.stats.render(canvas, tank, dt);
  }

  public renderDeath(canvas: Canvas, death: Protocol.Packet.Input.Death, dt: number) {
    this.stats.reset();
    this.deathScreen.render(canvas, death, dt);
  }

  public renderTouch(canvas: Canvas, drones: boolean) {
    this.touchControls.render(canvas, drones);
  }

  public toggleAuto() {
    const auto = (this.inputs.auto = !this.inputs.auto);
    this.notify(auto ? 'Auto mode: ON' : 'Auto mode: OFF');
  }

  public notify(text: string, color?: string, duration?: number) {
    this.notice.show(text, color, duration);
  }

  public clearNotices() {
    this.notice.clear();
  }

  public renderNotice(canvas: Canvas, dt: number) {
    this.notice.render(canvas, dt);
  }
}

export {XPBar} from './XPBar';
export {Stats} from './stats';
export {Leaderboard} from './Leaderboard';
export {DeathScreen} from './DeathScreen';
export {GameStats} from './GameStats';
export {Minimap} from './Minimap';
export {LeaderArrow} from './LeaderArrow';
export {Vignette} from './Vignette';
