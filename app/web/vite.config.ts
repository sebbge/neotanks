import {defineConfig} from 'vite';
import path from 'path';
import {apiPlugin} from './api';
import {showcasePlugin} from './api/showcase';

export default defineConfig({
  resolve: {
    alias: {
      '@': path.resolve(__dirname, 'src'),
    },
  },
  plugins: [apiPlugin(), showcasePlugin()],
});
