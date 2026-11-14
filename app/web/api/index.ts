import type {Plugin} from 'vite';

export const REGIONS = {
  local: {
    name: 'Local',
    url: 'ws://localhost:3001',
    lobbies: [
      {
        id: 'ffa',
        name: 'FFA',
      },
      {
        id: 't2',
        name: '2 Teams',
      },
      {
        id: 't4',
        name: '4 Teams',
      },
      {
        id: 'dom',
        name: 'Domination',
      },
    ],
  },
};

const routes: Record<string, unknown> = {
  '/meta/master': REGIONS,
};

export function apiPlugin(): Plugin {
  return {
    name: 'api',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const data = routes[req.url!];
        if (data === undefined) return next();
        res.setHeader('Content-Type', 'application/json');
        res.end(JSON.stringify(data));
      });
    },
  };
}
