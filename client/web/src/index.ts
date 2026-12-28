import type {Protocol, SnapshotSink} from '@/controller/Protocol';

import {Controller} from '@/controller';
import {World} from './world';
import {Player} from './player';
import {UI, Stats} from './ui';
import {Tank} from './world/entity';
import {paintColor} from './world/palette';

export const SYNC_BASE_FOV = 0.55;
export const SYNC_READY_FOV = 0.37;

export class Game {
  private state: Game.State = Game.State.Ready;

  private controller: Controller;
  private world: World;
  private player: Player;
  private ui: UI;
  private leaderboard: Protocol.Packet.Input.Leaderboard | null = null;

  constructor(app: HTMLElement) {
    const canvas = document.createElement('canvas');
    app.appendChild(canvas);

    this.controller = new Controller(this);
    this.world = new World(canvas, {tanks: []}); //TODO: render defs cache w hash
    this.player = new Player();
    this.player.inputs.setup(this.world.render.canvas, (e) => {
      if (e.code === 'Enter') this.respawn();
      if (e.code === 'F3') {
        e.preventDefault();
        this.world.render.toggleStats();
      }
      if (e.code === 'KeyE' && !e.repeat && this.state === Game.State.Playing) {
        this.ui.toggleAuto();
      }

      // stats
      const tank = this.player.getTank();
      if (tank && e.key >= '1' && e.key <= '8') {
        const stat = Stats.available(tank)[parseInt(e.key) - 1];
        if (stat !== undefined) this.controller.upgradeStat(stat);
      }
    });

    this.ui = new UI(this.controller, this.player.inputs, this.joinGame.bind(this), this.respawn.bind(this));
  }

  private respawn() {
    if (this.state !== Game.State.Playing || !this.player.isDead() || !this.controller.isConnected()) return;
    this.player.clearDeath();
    this.controller.joinGame(this.ui.getName());
  }

  private lastTick = 0;
  public start(): void {
    this.lastTick = performance.now();
    this.gameLoop();
    window.addEventListener('beforeunload', () => this.controller.disconnect());
  }

  private joinGame(name: string) {
    const regionUrl = this.ui.getRegionUrl();
    const lobbyId = this.ui.getLobbyId();
    if (!regionUrl || !lobbyId) return;

    if (this.controller.isConnected() && this.controller.getUrl() === regionUrl) {
      this.controller.switchLobby(lobbyId);
      this.controller.joinGame(name);
      return;
    }

    this.controller.disconnect();
    this.controller.setUrl(regionUrl);
    this.controller
      .connect()
      .then(() => {
        this.controller.switchLobby(lobbyId);
        this.controller.joinGame(name);
      })
      .catch(() => {
        console.warn('could not connect to server');
      });
  }

  // onPacket
  public sink(): SnapshotSink {
    return this.world.update;
  }

  public p_welcome(payload: Protocol.Packet.Input.Welcome) {
    this.world.clear();
    this.player.reset();
    this.leaderboard = null;
    this.player.setId(payload.playerId);
    this.world.setBounds(payload.worldBounds);
    this.world.setBases(payload.bases);
    this.world.render.mode = payload.mode;
    this.world.render.regenDelay = payload.regenDelay;
    this.world.setDefs(payload.defs);
    this.world.setTickRate(payload.tickRate);
    this.world.setXpTable(payload.xpPerLevel);
    this.ui.clearNotices();
    if (this.state === Game.State.Playing) {
      this.state = Game.State.Ready;
      this.ui.setVisible(true);
    }
  }

  public p_bases(payload: Protocol.Packet.Input.Bases) {
    this.world.setBaseTeams(payload.teams);
  }

  public p_notify(payload: Protocol.Packet.Input.Notify) {
    this.ui.notify(payload.text, paintColor(payload.paint), payload.duration);
  }

  public p_death(payload: Protocol.Packet.Input.Death) {
    this.player.setDeath(payload);
  }

  public p_leaderboard(payload: Protocol.Packet.Input.Leaderboard) {
    this.leaderboard = payload;
  }

  //

  private gameLoop = (): void => {
    requestAnimationFrame(this.gameLoop);

    const now = performance.now();
    const dt = (now - this.lastTick) / 1000;
    this.lastTick = now;

    this.ui.updateStatus(this.controller.isConnected());
    if (!this.controller.isConnected()) {
      if (this.state === Game.State.Playing) {
        this.world.clear();
        this.player.reset();
        console.error('connection lost');
        this.state = Game.State.Ready;
        this.ui.setVisible(true);
      }
      return;
    }

    const renderTick = this.world.update.renderTick(now);
    this.world.update.locals(dt);
    this.player.retrieve(this.world);
    const localTank = this.player.getTank();
    if (this.state === Game.State.Ready && localTank) this.state = Game.State.Playing;

    const net = {
      region: this.ui.getRegionName(),
      latency: this.controller.latency,
      avgPacketSize: this.controller.avgPacketSize,
      bytesPerSec: this.controller.bytesPerSec,
      tps: this.controller.tps,
    };

    if (this.state === Game.State.Playing) {
      this.ui.setVisible(false);

      const def = localTank ? this.world.render.defOf(localTank.kindId) : undefined;
      if (localTank) {
        const input = this.player.buildInput(this.world.render.canvas, def);
        if (input) this.controller.input(input);
        this.world.spectate(dt, localTank.pos, localTank.fov);
      } else this.world.spectateFocus(dt, SYNC_READY_FOV);

      this.world.render.render(this.player, net, this.world.bounds, this.leaderboard, renderTick, dt);

      const death = this.player.getDeath();
      if (localTank) {
        this.ui.renderTouch(this.world.render.canvas, Tank.hasDrones(def));
        this.ui.renderEvolution(this.world.render.canvas, localTank, this.world.render.defs.get(), dt);
        this.ui.renderStats(this.world.render.canvas, localTank, dt);
      } else if (death) {
        this.ui.renderDeath(this.world.render.canvas, death, dt);
      }
      this.ui.renderNotice(this.world.render.canvas, dt);
    } else if (this.state === Game.State.Ready) {
      this.ui.setVisible(true);

      this.world.spectate(dt, {x: 0, y: 0}, SYNC_READY_FOV, 0);
      this.world.render.render(this.player, net, this.world.bounds, null, renderTick, dt);
      this.ui.renderNotice(this.world.render.canvas, dt);
    }
  };
}
export namespace Game {
  export enum State {
    NotReady,
    Ready,
    Playing,
  }
}
