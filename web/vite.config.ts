import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// The built site goes to ../site, served as is (any static host).
export default defineConfig({
  plugins: [react()],
  base: './',
  build: { outDir: '../site', emptyOutDir: true, target: 'es2022' },
});
