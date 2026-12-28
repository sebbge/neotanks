import fs from 'fs';
import https from 'https';
import path from 'path';
import type {Plugin, ViteDevServer} from 'vite';
import {createCanvas, type SKRSContext2D} from '@napi-rs/canvas';
import type {Protocol} from '../src/controller/Protocol';
import {REGIONS} from '.';

const PORT = 5174;
const DEFS_TTL_MS = 5000;
const WIDTH = 240;
const HEIGHT = 96;
const PAD = 8;
const TANK_BOX = HEIGHT - PAD * 2;
const DRAFT = 400;
const ANGLE = -Math.PI / 4;
const FONT = '"Segoe UI", Arial, sans-serif';
const BODY = '#5F79F2';
const EDGE = 0.75;
const TEXT = '#ffffff';
const OUTLINE = '#2a2d33';

type EntityModule = typeof import('../src/world/entity');
type InputModule = typeof import('../src/controller/Protocol/Input');

export function showcasePlugin(): Plugin {
  return {
    name: 'showcase',
    apply: 'serve',
    configureServer(server) {
      const certDir = path.join(server.config.root, '.cert');
      const key = path.join(certDir, 'localhost-key.pem');
      const cert = path.join(certDir, 'localhost.pem');
      if (!fs.existsSync(key) || !fs.existsSync(cert)) return;

      const defs = defsSource(server);
      const https_ = https.createServer({key: fs.readFileSync(key), cert: fs.readFileSync(cert)}, async (req, res) => {
        const match = /^\/tank\/([^/?]+)\.png/.exec(req.url ?? '');
        if (!match) return void res.writeHead(404).end();
        try {
          const def = (await defs()).find((d) => plain(d.name) === plain(decodeURIComponent(match[1]!)));
          if (!def) return void res.writeHead(404).end('unknown tank');
          const {Tank} = (await server.ssrLoadModule('/src/world/entity/index.ts')) as EntityModule;
          res.writeHead(200, {'Content-Type': 'image/png', 'Cache-Control': 'no-store'});
          res.end(render(Tank, def));
        } catch (e) {
          res.writeHead(503).end(String(e));
        }
      });
      https_.listen(PORT, 'localhost');
      server.httpServer?.once('close', () => https_.close());
    },
  };
}

function defsSource(server: ViteDevServer) {
  let cached: {at: number; defs: Promise<Protocol.TankDef[]>} | null = null;
  return () => {
    if (!cached || Date.now() - cached.at > DEFS_TTL_MS) {
      const defs = fetchDefs(server);
      defs.catch(() => (cached = null));
      cached = {at: Date.now(), defs};
    }
    return cached.defs;
  };
}

async function fetchDefs(server: ViteDevServer): Promise<Protocol.TankDef[]> {
  const {InputPacket} = (await server.ssrLoadModule('/src/controller/Protocol/Input.ts')) as InputModule;
  const ws = new WebSocket(`${REGIONS.local.url}/${REGIONS.local.lobbies[0]!.id}`);
  ws.binaryType = 'arraybuffer';
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => fail(new Error('game server timeout')), 3000);
    const fail = (e: Error) => {
      clearTimeout(timer);
      ws.close();
      reject(e);
    };
    ws.onerror = () => fail(new Error(`game server unreachable at ${REGIONS.local.url}`));
    ws.onmessage = (e) => {
      const data = e.data as ArrayBuffer;
      if (new Uint8Array(data)[0] !== InputPacket.Opcode.Welcome) return;
      const decoded = new InputPacket().decode(data, {} as never);
      clearTimeout(timer);
      ws.close();
      if (decoded?.type === InputPacket.Opcode.Welcome) resolve(decoded.payload.defs.tanks);
      else reject(new Error('unexpected packet'));
    };
  });
}

function render(Tank: EntityModule['Tank'], def: Protocol.TankDef): Buffer {
  const canvas = createCanvas(WIDTH, HEIGHT);
  const ctx = canvas.getContext('2d');

  const tank = drawTank(Tank, def);
  const scale = Math.min(1, TANK_BOX / Math.max(tank.width, tank.height));
  const [w, h] = [tank.width * scale, tank.height * scale];
  ctx.drawImage(tank, PAD + (TANK_BOX - w) / 2, PAD + (TANK_BOX - h) / 2, w, h);

  const x = PAD * 2 + TANK_BOX;
  const room = WIDTH - x - PAD;
  const lines = [{text: def.name, size: 20, color: TEXT}];
  if (def.class) lines.push({text: def.class.name, size: 14, color: def.class.color});
  if (def.tags.length) lines.push({text: def.tags.join(' · '), size: 14, color: TEXT});
  const lead = (size: number) => size * 1.35;
  let y = (HEIGHT - lines.reduce((sum, l) => sum + lead(l.size), 0)) / 2;
  ctx.textBaseline = 'middle';
  for (const line of lines) {
    outlined(ctx, line.text, x, y + lead(line.size) / 2, line.size, room, line.color);
    y += lead(line.size);
  }

  return canvas.toBuffer('image/png');
}

function drawTank(Tank: EntityModule['Tank'], def: Protocol.TankDef) {
  const draft = createCanvas(DRAFT, DRAFT);
  const ctx = draft.getContext('2d');
  const radius = (DRAFT * 0.45) / Tank.reach(def);
  ctx.lineWidth = radius * 0.12;
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  Tank.draw(
    ctx as unknown as CanvasRenderingContext2D,
    def,
    DRAFT / 2,
    DRAFT / 2,
    radius,
    ANGLE,
    BODY,
    undefined,
    darken
  );

  const {data} = ctx.getImageData(0, 0, DRAFT, DRAFT);
  let [minX, minY, maxX, maxY] = [DRAFT, DRAFT, 0, 0];
  for (let y = 0; y < DRAFT; y++) {
    for (let x = 0; x < DRAFT; x++) {
      if (data[(y * DRAFT + x) * 4 + 3]! === 0) continue;
      minX = Math.min(minX, x);
      minY = Math.min(minY, y);
      maxX = Math.max(maxX, x);
      maxY = Math.max(maxY, y);
    }
  }
  const [w, h] = [maxX - minX + 1, maxY - minY + 1];
  const crop = createCanvas(w, h);
  crop.getContext('2d').drawImage(draft, minX, minY, w, h, 0, 0, w, h);
  return crop;
}

function outlined(ctx: SKRSContext2D, text: string, x: number, y: number, size: number, room: number, color: string) {
  ctx.font = `600 ${size}px ${FONT}`;
  const fit = Math.min(size, (size * room) / ctx.measureText(text).width);
  ctx.font = `600 ${fit}px ${FONT}`;
  ctx.lineJoin = 'round';
  ctx.lineWidth = fit * 0.28;
  ctx.strokeStyle = OUTLINE;
  ctx.strokeText(text, x, y);
  ctx.fillStyle = color;
  ctx.fillText(text, x, y);
}

function darken(hex: string): string {
  const n = parseInt(hex.slice(1), 16);
  const ch = (shift: number) =>
    Math.floor(((n >> shift) & 0xff) * EDGE)
      .toString(16)
      .padStart(2, '0');
  return `#${ch(16)}${ch(8)}${ch(0)}`;
}

function plain(name: string): string {
  return name.replace(/[^a-z0-9]/gi, '').toLowerCase();
}
