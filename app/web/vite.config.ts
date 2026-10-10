import {defineConfig} from 'vite';
import path from 'path';
import {apiPlugin} from './api';

export default defineConfig({
  resolve: {
    alias: {
      '@': path.resolve(__dirname, 'src'),
    },
  },
  plugins: [apiPlugin()],
});
