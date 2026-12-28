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

export function apiPlugin(): Plugin {
  return {
    name: 'api',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        if (req.url !== '/meta/master') return next();
        const {hostname} = new URL(`http://${req.headers.host}`);
        const local = {...REGIONS.local, url: REGIONS.local.url.replace('localhost', hostname)};
        res.setHeader('Content-Type', 'application/json');
        res.end(JSON.stringify({...REGIONS, local}));
      });
    },
  };
}
