import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';

// The build is one HTML file that also works opened straight from the disk.
export default defineConfig({
  plugins: [svelte(), viteSingleFile()],
  worker: { format: 'iife' },
  build: { target: 'es2022', chunkSizeWarningLimit: 6000 },
  // The icon lies beside the app's folder.
  server: { port: 5183, strictPort: true, fs: { allow: ['..'] } },
});
