import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// The built site goes to ../site, served as is (any static host). On Vercel
// (project root: web) it stays inside the project, in dist.
const vercel = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env.VERCEL;

export default defineConfig({
  plugins: [react()],
  base: './',
  build: {
    outDir: vercel ? 'dist' : '../site',
    emptyOutDir: true,
    target: 'es2022',
    // The only chunk above 500 kB is the 3D orb (three.js), loaded lazily
    // after the page is shown: it does not delay the first paint.
    chunkSizeWarningLimit: 600,
  },
});
